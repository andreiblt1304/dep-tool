use axum::http::{HeaderMap, HeaderValue};
use reqwest::{RequestBuilder, header::ACCEPT};
use serde::Deserialize;

use crate::error::{AppError, AppResult};

const GH_BASE_URL: &str = "https://api.github.com";
const GH_HEADER: (&str, &str) = ("X-GitHub-Api-Version", "2026-03-10");
const ACCEPT_HEADER_VAL: &str = "application/vnd.github+json";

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
    secret: String,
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

pub async fn fetch_releases(
    client: &reqwest::Client,
    secret: String,
    repo_url: &str,
) -> AppResult<Vec<TagData>> {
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
        .json::<Vec<TagData>>()
        .await
        .map_err(|e| AppError::new(e.to_string()))
}

fn build_request(client: &reqwest::Client, secret: String, url: &String) -> RequestBuilder {
    let (gh_header_key, gh_header_val) = GH_HEADER;
    let mut header_map = HeaderMap::new();
    header_map.insert(ACCEPT, HeaderValue::from_str(ACCEPT_HEADER_VAL).unwrap());
    header_map.insert(gh_header_key, HeaderValue::from_str(gh_header_val).unwrap());
    header_map.insert("User-Agent", HeaderValue::from_str("dep-tool").unwrap());

    client.get(url).headers(header_map).bearer_auth(secret)
}
