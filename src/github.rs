use std::os::macos::raw::stat;

use axum::http::{HeaderMap, HeaderValue};
use serde::Deserialize;

use crate::{
    error::{AppError, AppResult},
    state::AppState,
};

const GH_BASE_URL: &str = "https://api.github.com";
const GH_HEADER: (&str, &str) = ("X-GitHub-Api-Version", "2026-03-10");

enum GhResource {
    Tags,
    Issues,
}

impl GhResource {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Tags => "/tags",
            Self::Issues => "/issues",
        }
    }
}

#[derive(Deserialize, Debug)]
pub struct TagsData {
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
) -> AppResult<Vec<TagsData>> {
    let url = format!("{}{}{}", GH_BASE_URL, repo_url, GhResource::Tags.as_str());
    let (header_key, header_val) = GH_HEADER;
    // let mut header_map = HeaderMap::new();
    let response = client
        .get(url)
        .header("Accept", "application/vnd.github+json")
        .bearer_auth(secret)
        .header(header_key, header_val)
        .header("User-Agent", "dep-tool")
        .send()
        .await
        .map_err(|e| AppError::new(e.to_string()))?;

    response
        .json::<Vec<TagsData>>()
        .await
        .map_err(|e| AppError::new(e.to_string()))
}
