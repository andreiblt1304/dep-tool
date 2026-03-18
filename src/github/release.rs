use std::{ops::Add, str::FromStr};

use chrono::DateTime;
use serde::Deserialize;

use crate::{
    error::{AppError, AppResult},
    github::{GH_BASE_URL, GhResource, build_request},
};

#[derive(Deserialize, Debug, Default)]
pub struct ReleaseData {
    url: String,
    html_url: String,
    id: u64,
    author: Author,
    version: Version,
    target_commitish: String,
    name: String,
    published_at: String, // serde with flag
    tarball_url: String,
    zipball_url: String,
    body: String,
}

#[derive(Deserialize, Debug, Default, PartialEq, Clone)]
pub struct Version {
    major: u32,
    minor: u32,
    patch: u32,
}

impl FromStr for Version {
    type Err = ();

    fn from_str(v: &str) -> Result<Self, Self::Err> {
        let chars = v.chars().filter(|c| c.is_numeric()).collect::<Vec<char>>();

        if chars.len() != 3 {
            return Err(());
        }

        let major = chars[0].to_digit(10);
        let minor = chars[1].to_digit(10);
        let patch = chars[2].to_digit(10);

        match (major, minor, patch) {
            (Some(major), Some(minor), Some(patch)) => Ok(Self {
                major,
                minor,
                patch,
            }),
            _ => Err(()),
        }
    }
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
    let url = format!(
        "{}{}{}",
        GH_BASE_URL,
        repo_url,
        GhResource::Releases.as_str()
    );
    let response = build_request(client, secret, &url)
        .send()
        .await
        .map_err(|e| AppError::new(e.to_string()))?;

    response
        .json::<Vec<ReleaseData>>()
        .await
        .map_err(|e| AppError::new(format!("Error at parsing to response type: {}", e)))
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
