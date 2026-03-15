use serde::Deserialize;

use crate::{
    error::{AppError, AppResult},
    github::{GH_BASE_URL, GhResource, build_request},
};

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
