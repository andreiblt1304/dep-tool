use std::ops::Add;

use chrono::{DateTime, Local};
use serde::Deserialize;

use crate::{
    error::{AppError, AppResult},
    github::{GH_BASE_URL, GhResource, build_request},
};

#[derive(Deserialize, Debug)]
pub struct ReleaseData {
    url: String,
    html_url: String,
    id: u64,
    author: Author,
    tag_name: String,
    target_commitish: String,
    name: String,
    published_at: String, // serde with flag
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

pub async fn compare_releases(v1: &str, v2: &str, releases: &[ReleaseData]) -> AppResult<String> {
    let release_one = releases.iter().enumerate().find(|(_, r)| r.tag_name == v1);
    let release_two = releases.iter().enumerate().find(|(_, r)| r.tag_name == v2);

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

            let mut res = String::new();
            releases[idx_two..idx_one].iter().for_each(|r| {
                res = res.clone().add(&r.tag_name);
                res.push('\n');
                res = res.clone().add(&r.body);
            });

            Ok(res)
        }
        _ => Err(AppError::new("releases not found")),
    }
}
