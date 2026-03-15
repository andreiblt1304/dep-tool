use serde::Deserialize;

use crate::{
    error::{AppError, AppResult},
    github::{GH_BASE_URL, GhResource, build_request},
};

#[derive(Deserialize, Debug)]
pub struct ReleaseResponse {
    url: String,
    html_url: String,
    id: u64,
    author: Author,
    tag_name: String,
    target_commitish: String,
    name: String,
    published_at: String,
    tarball_url: String,
    zipball_url: String,
    body: String,
}

#[derive(Deserialize, Debug)]
pub struct Author {
    id: u64,
    url: String,
    html_url: String,
}

pub async fn fetch_releases(
    client: &reqwest::Client,
    secret: &String,
    repo_url: &str,
) -> AppResult<Vec<ReleaseResponse>> {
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
        .json::<Vec<ReleaseResponse>>()
        .await
        .map_err(|e| AppError::new(format!("Error at parsing to response type: {}", e)))
}
