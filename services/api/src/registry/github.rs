use std::{fmt, str::FromStr};

use axum::http::{HeaderMap, HeaderValue};
use reqwest::{RequestBuilder, header::ACCEPT};
use serde::Deserialize;

use crate::error::{AppError, AppResult, GithubError, VersionParseError};

pub const GH_BASE_URL: &str = "https://api.github.com/repos";
pub const GH_HEADER: (&str, &str) = ("X-GitHub-Api-Version", "2026-03-10");
pub const ACCEPT_HEADER_VAL: &str = "application/vnd.github+json";

enum GhResource {
    Releases,
}

impl GhResource {
    pub fn as_str(&self) -> &str {
        match self {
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

#[derive(Deserialize, Debug, Default)]
pub struct ReleaseResponse {
    url: String,
    id: u64,
    #[serde(rename(deserialize = "tag_name"))]
    version: String,
    name: String,
    published_at: String, // serde with flag
    body: String,
}

#[derive(Deserialize, Debug, Default)]
#[serde(try_from = "ReleaseResponse")]
pub struct ReleaseData {
    pub url: String,
    pub id: u64,
    pub version: Version,
    pub name: String,
    pub published_at: String, // serde with flag
    pub body: String,
}

impl TryFrom<ReleaseResponse> for ReleaseData {
    type Error = AppError;

    fn try_from(r: ReleaseResponse) -> Result<Self, AppError> {
        let version = Version::from_str(r.version.as_str())
            .map_err(|e| AppError::Github(GithubError::InvalidTagVersion(e)))?;
        Ok(Self {
            url: r.url,
            id: r.id,
            version,
            name: r.name,
            published_at: r.published_at,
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
    type Err = VersionParseError;

    fn from_str(v: &str) -> Result<Self, Self::Err> {
        let split = v.split('.').collect::<Vec<&str>>();

        let (major, minor, patch) = parse_releases(split)?;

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
fn parse_releases(split: Vec<&str>) -> Result<(u32, u32, u32), VersionParseError> {
    use VersionParseError::*;
    let major = match split.first() {
        Some(v) => v.chars().filter(|c| c.is_numeric()).collect::<String>(),
        None => return Err(MissingMajor),
    };
    let minor = match split.get(1) {
        Some(v) => v.chars().filter(|c| c.is_numeric()).collect::<String>(),
        None => return Err(MissingMinor),
    };
    let patch = match split.last() {
        Some(v) => v.chars().filter(|c| c.is_numeric()).collect::<String>(),
        None => return Err(MissingPatch),
    };

    let major = major.parse::<u32>().map_err(|_| InvalidMajor)?;
    let minor = minor.parse::<u32>().map_err(|_| InvalidMinor)?;
    let patch = patch.parse::<u32>().map_err(|_| InvalidPatch)?;

    Ok((major, minor, patch))
}

pub async fn fetch_releases(
    client: &reqwest::Client,
    secret: &String,
    repo_url: &str,
) -> AppResult<Vec<ReleaseData>> {
    use AppError::Github;
    use GithubError::*;

    let prefix = "https://github.com/";
    let repo_sufix = repo_url.strip_prefix(prefix).unwrap();
    let url = format!(
        "{}/{}{}",
        GH_BASE_URL,
        repo_sufix,
        GhResource::Releases.as_str()
    );

    let (gh_header_key, gh_header_val) = GH_HEADER;

    ureq::get(url)
        .header("User-Agent", "deptool")
        .header(gh_header_key, gh_header_val)
        .header("Authorization", format!("Bearer {}", secret))
        .call()
        .map_err(|e| Github(FetchError(e.to_string())))?
        .body_mut()
        .read_json::<Vec<ReleaseData>>()
        .map_err(|e| Github(ParseError(e.to_string())))
}

#[derive(Deserialize)]
struct GhReleaseRes {
    body: Vec<ReleaseData>,
}
