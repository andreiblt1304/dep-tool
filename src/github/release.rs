use std::ops::Add;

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
    version: String,
    target_commitish: String,
    name: String,
    published_at: String, // serde with flag
    tarball_url: String,
    zipball_url: String,
    body: String,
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

// TODO: compile time checking for versions
pub async fn compare_releases(v1: &str, v2: &str, releases: &[ReleaseData]) -> AppResult<String> {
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
        res = res.clone().add(&r.version);
        res.push('\n');
        res = res.clone().add(&r.body);
    });

    res
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_mock_releases() -> Vec<ReleaseData> {
        let v1 = ReleaseData {
            version: "v1".to_string(),
            published_at: "2020-02-26T20:39:13Z".to_string(),
            ..Default::default()
        };
        let v2 = ReleaseData {
            version: "v2".to_string(),
            published_at: "2020-02-27T20:39:13Z".to_string(),
            ..Default::default()
        };

        vec![v1, v2]
    }

    #[tokio::test]
    async fn test_compare_releases_wrong_order() {
        let releases = get_mock_releases();
        let res = compare_releases(
            &releases[1].version.clone(),
            &releases[0].version.clone(),
            &releases,
        )
        .await;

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
        let res = compare_releases(
            &releases[0].version.clone(),
            &releases[0].version.clone(),
            &releases,
        )
        .await;

        match res {
            Err(e) => assert_eq!(e, AppError::new("Same releases provided")),
            _ => panic!("Test should've failed"),
        }
    }

    #[tokio::test]
    async fn test_compare_releases_ok() {
        let releases = get_mock_releases();
        let res = compare_releases(
            &releases[0].version.clone(),
            &releases[1].version.clone(),
            &releases,
        )
        .await;

        let expected = concat_bodies(0, 1, &releases);

        match res {
            Ok(v) => assert_eq!(v, expected),
            _ => panic!("Test should've passed"),
        }
    }
}
