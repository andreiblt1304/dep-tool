use std::{error::Error, ffi::os_str::Display, fmt, ops::Add, str::FromStr};

use axum::http::{HeaderMap, HeaderValue};
use chrono::DateTime;
use reqwest::{RequestBuilder, header::ACCEPT};
use serde::Deserialize;

use crate::error::{AppError, AppResult};

pub const GH_BASE_URL: &str = "https://api.github.com/repos";
pub const GH_HEADER: (&str, &str) = ("X-GitHub-Api-Version", "2026-03-10");
pub const ACCEPT_HEADER_VAL: &str = "application/vnd.github+json";

enum GhResource {
    Tags,
    Issues,
    Releases,
}

impl GhResource {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Tags => "/tags",
            Self::Issues => "/issues",
            Self::Releases => "/releases",
        }
    }
}

fn build_request(client: &reqwest::Client, secret: &String, url: &str) -> RequestBuilder {
    let (gh_header_key, gh_header_val) = GH_HEADER;
    let mut header_map = HeaderMap::new();
    header_map.insert(ACCEPT, HeaderValue::from_str(ACCEPT_HEADER_VAL).unwrap());
    header_map.insert(gh_header_key, HeaderValue::from_str(gh_header_val).unwrap());
    header_map.insert("User-Agent", HeaderValue::from_str("dep-tool").unwrap());

    client.get(url).headers(header_map).bearer_auth(secret)
}

#[derive(Deserialize, Debug)]
pub struct TagData {
    pub name: String,
    zipball_url: String,
    tarball_url: String,
    commit: TagCommit,
    node_id: String,
}

#[derive(Deserialize, Debug)]
pub struct TagCommit {
    sha: String,
    url: String,
}

pub async fn fetch_tags(
    client: &reqwest::Client,
    secret: &String,
    repo_url: &str,
) -> AppResult<Vec<TagData>> {
    let url = format!("{}{}{}", GH_BASE_URL, repo_url, GhResource::Tags.as_str());
    let response = build_request(client, secret, &url)
        .send()
        .await
        .map_err(|e| AppError::new(e.to_string()))?;

    response
        .json::<Vec<TagData>>()
        .await
        .map_err(|e| AppError::new(e.to_string()))
}

#[derive(Deserialize, Debug, Default)]
pub struct ReleaseResponse {
    url: String,
    //html_url: String,
    id: u64,
    //author: Author,
    #[serde(rename(deserialize = "tag_name"))]
    version: String,
    //target_commitish: String,
    name: String,
    published_at: String, // serde with flag
    //tarball_url: String,
    //zipball_url: String,
    body: String,
}

#[derive(Deserialize, Debug, Default)]
#[serde(try_from = "ReleaseResponse")]
pub struct ReleaseData {
    pub url: String,
    //pub html_url: String,
    pub id: u64,
    //pub author: Author,
    pub version: Version,
    //pub target_commitish: String,
    pub name: String,
    pub published_at: String, // serde with flag
    //pub tarball_url: String,
    //pub zipball_url: String,
    pub body: String,
}

impl TryFrom<ReleaseResponse> for ReleaseData {
    type Error = AppError;

    fn try_from(r: ReleaseResponse) -> Result<Self, AppError> {
        let version = Version::from_str(r.version.as_str())
            .map_err(|_| AppError::new("Invalid tag version"))?;
        Ok(Self {
            url: r.url,
            //html_url: r.html_url,
            id: r.id,
            //author: r.author,
            version,
            //target_commitish: r.target_commitish,
            name: r.name,
            published_at: r.published_at,
            //tarball_url: r.tarball_url,
            //zipball_url: r.zipball_url,
            body: r.body,
        })
    }
}

#[derive(Deserialize, Debug, Default, PartialEq, Clone)]
pub struct Version {
    major: u32,
    minor: u32,
    patch: u32,
}

impl FromStr for Version {
    type Err = String;

    fn from_str(v: &str) -> Result<Self, Self::Err> {
        let split = v.split('.').collect::<Vec<&str>>();

        let (major, minor, patch) =
            parse_releases(split).map_err(|_| "Error at parsing releases")?;

        Ok(Self {
            major,
            minor,
            patch,
        })
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "{}",
            self.major.to_string() + "." + &self.minor.to_string() + "." + &self.patch.to_string(),
        )
    }
}
fn parse_releases(split: Vec<&str>) -> Result<(u32, u32, u32), String> {
    let major = match split.first() {
        Some(v) => v.chars().filter(|c| c.is_numeric()).collect::<String>(),
        None => return Err("Missing major release".to_string()),
    };
    let minor = match split.get(1) {
        Some(v) => v.chars().filter(|c| c.is_numeric()).collect::<String>(),
        None => return Err("Missing minor release".to_string()),
    };
    let patch = match split.last() {
        Some(v) => v.chars().filter(|c| c.is_numeric()).collect::<String>(),
        None => return Err("Missing patch release".to_string()),
    };

    let major = major
        .parse::<u32>()
        .map_err(|_| "Major release not valid number")?;
    let minor = minor
        .parse::<u32>()
        .map_err(|_| "Minor release not valid number")?;
    let patch = patch
        .parse::<u32>()
        .map_err(|_| "Patch release not valid number")?;

    Ok((major, minor, patch))
}

#[derive(Deserialize, Debug, Default)]
pub struct Author {
    id: u64,
    url: String,
    html_url: String,
}

pub async fn fetch_releases(
    client: &reqwest::Client,
    secret: &String,
    repo_url: &str,
) -> AppResult<Vec<ReleaseData>> {
    let prefix = "https://github.com/";
    let repo_sufix = repo_url.strip_prefix(prefix).unwrap();
    let url = format!(
        "{}/{}{}",
        GH_BASE_URL,
        repo_sufix,
        GhResource::Releases.as_str()
    );

    println!("{url}");
    let response = build_request(client, secret, &url)
        .send()
        .await
        .map_err(|e| AppError::new(format!("Error at fetching github API data: {}", e)))?;

    response.json::<Vec<ReleaseData>>().await.map_err(|e| {
        AppError::new(format!(
            "Error at parsing to response type: {:?}",
            e.source()
        ))
    })
}

pub async fn compare_releases(
    raw_v1: &str,
    raw_v2: &str,
    releases: &[ReleaseData],
) -> AppResult<String> {
    let (v1, v2) = match (Version::from_str(raw_v1), Version::from_str(raw_v2)) {
        (Ok(v1), Ok(v2)) => (v1, v2),
        _ => return Err(AppError::new("Could not parse release versions")),
    };

    let release_one = releases.iter().enumerate().find(|(_, r)| r.version == v1);
    let release_two = releases.iter().enumerate().find(|(_, r)| r.version == v2);

    match (release_one, release_two) {
        (Some(one), Some(two)) => {
            let (idx_one, r_one) = one;
            let (idx_two, r_two) = two;
            let date_one = DateTime::parse_from_rfc3339(&r_one.published_at)
                .map_err(|e| AppError::new(format!("Err at release compare {}", e)))?;
            let date_two = DateTime::parse_from_rfc3339(&r_two.published_at)
                .map_err(|e| AppError::new(format!("Err at release compare {}", e)))?;

            if date_one > date_two {
                return Err(AppError::new(
                    "First release was published after the second",
                ));
            }
            if date_one == date_two {
                return Err(AppError::new("Same releases provided"));
            }

            let res = concat_bodies(idx_one, idx_two, releases);

            Ok(res)
        }
        _ => Err(AppError::new("releases not found")),
    }
}

fn concat_bodies(idx_one: usize, idx_two: usize, releases: &[ReleaseData]) -> String {
    let mut res = String::new();
    releases[idx_one..idx_two].iter().for_each(|r| {
        res.push('\n');
        res = res.clone().add(&r.body);
    });

    res
}

#[cfg(test)]
mod version_tests {
    use super::*;

    #[test]
    fn from_string_test() {
        let input = "v1.2.3";

        let version = Version::from_str(input);

        assert_eq!(
            version,
            Ok(Version {
                major: 1,
                minor: 2,
                patch: 3
            })
        );
    }
}

#[cfg(test)]
mod compare_releases_tests {
    use super::*;

    fn get_mock_releases() -> Vec<ReleaseData> {
        let v1 = ReleaseData {
            version: Version::from_str("v1.0.0").unwrap(),
            published_at: "2020-02-26T20:39:13Z".to_string(),
            ..Default::default()
        };
        let v2 = ReleaseData {
            version: Version::from_str("v2.0.0").unwrap(),
            published_at: "2020-02-27T20:39:13Z".to_string(),
            ..Default::default()
        };

        vec![v1, v2]
    }

    #[tokio::test]
    async fn test_compare_releases_wrong_order() {
        let releases = get_mock_releases();
        let first = "v1.0.0";
        let second = "v2.0.0";
        let res = compare_releases(second, first, &releases).await;

        match res {
            Err(e) => assert_eq!(
                e,
                AppError::new("First release was published after the second")
            ),
            _ => panic!("Test should've failed"),
        }
    }

    #[tokio::test]
    async fn test_compare_releases_same_release() {
        let releases = get_mock_releases();
        let first = "v1.0.0";
        let res = compare_releases(first, first, &releases).await;

        match res {
            Err(e) => assert_eq!(e, AppError::new("Same releases provided")),
            _ => panic!("Test should've failed"),
        }
    }

    #[tokio::test]
    async fn test_compare_releases_ok() {
        let releases = get_mock_releases();
        let res = compare_releases("v1.0.0", "v2.0.0", &releases).await;

        let expected = concat_bodies(0, 1, &releases);

        match res {
            Ok(v) => assert_eq!(v, expected),
            _ => panic!("Test should've passed"),
        }
    }
}
