use std::{collections::HashMap, sync::Arc};

use tokio::sync::Mutex;

use crate::{
    error::{AppError, AppResult},
    registry::{
        crates::{CrateInfo, CratesIOResponse},
        github::fetch_releases,
    },
    state::AppState,
    types::parsing::ParsedLine,
    vault::GH_SECRET,
};
const CRATES_URL: &str = "https://crates.io/api/v1/crates";

pub struct Query<S> {
    input: ParsedLine,
    state: S,
}

pub struct Crates;
impl Query<Crates> {
    pub fn new(input: ParsedLine) -> Self {
        Self {
            input,
            state: Crates,
        }
    }

    pub async fn query_crates(self, client: &reqwest::Client) -> AppResult<Query<Github>> {
        let mut crates = Vec::with_capacity(self.input.deps.len());
        for dep in self.input.deps.iter() {
            let url = CRATES_URL.to_string() + "/" + &dep.name;

            let res = client
                .get(url)
                .header("User-Agent", "dep-tool")
                .send()
                .await
                .map_err(|e| AppError::new(format!("Error at fetching crate info: {}", e)))?;

            let parsed = res
                .json::<CratesIOResponse>()
                .await
                .map_err(|e| AppError::new(format!("Error at parsing json to struct: {}", e)))?;

            crates.push(CrateInfo::new_from_res(parsed));
        }

        Ok(Query {
            input: self.input,
            state: Github { crates },
        })
    }
}

pub struct Github {
    crates: Vec<CrateInfo>,
}

impl Query<Github> {
    pub async fn query_github(self, state: Arc<Mutex<AppState>>) -> AppResult<Query<Result>> {
        let guard = state.lock().await;
        let secrets_guard = guard
            .secrets
            .read()
            .map_err(|e| AppError::new(format!("Error at retrieving app secrets: {}", e)))?;

        let Some(gh_secret) = secrets_guard.get(GH_SECRET) else {
            return Err(AppError::new("GH secret not found"));
        };
        let mut releases_map = HashMap::with_capacity(self.state.crates.len());
        for cr in self.state.crates.iter() {
            let url = cr.repository.clone() + "/" + "releases";
            let releases = fetch_releases(&guard.client, gh_secret, &url).await?;
            releases_map.insert(cr.name.clone(), releases);
        }

        let mut result = HashMap::with_capacity(self.state.crates.len());
        for (name, releases) in releases_map {
            let (first, last) = (releases.first().unwrap(), releases.last().unwrap());
            let mut body = last.version.to_string() + " - " + &first.version.to_string();
            body.push('\n');

            for release in releases {
                body = body + &release.body;
                body.push('\n');
            }

            result.insert(name, body);
        }

        Ok(Query {
            input: self.input,
            state: Result { inner: result },
        })
    }
}

// type for crate name
pub struct Result {
    inner: HashMap<String, String>,
}

impl Query<Result> {
    pub fn take(self) -> HashMap<String, String> {
        self.state.inner
    }
}
