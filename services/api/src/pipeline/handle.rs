use std::{collections::HashMap, sync::Arc};

use crate::{
    error::{AppError, AppResult, HandlerError},
    pipeline::parsing::ParsedLine,
    registry::{
        crates::{CrateInfo, CratesIOResponse},
        github::fetch_releases,
    },
    state::AppState,
    vault::{GithubSecret, get_secret},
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
        use AppError::Handler;
        use HandlerError::*;

        let mut crates = Vec::with_capacity(self.input.deps.len());
        for dep in self.input.deps.iter() {
            let url = CRATES_URL.to_string() + "/" + &dep.name;

            let res = client
                .get(url)
                .header("User-Agent", "dep-tool")
                .send()
                .await
                .map_err(|e| Handler(FetchError(e.to_string())))?;

            let parsed = res
                .json::<CratesIOResponse>()
                .await
                .map_err(|e| Handler(ParseError(e.to_string())))?;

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
    pub async fn query_github(self, state: Arc<AppState>) -> AppResult<Query<HandleResult>> {
        let gh_secret = get_secret::<GithubSecret>(&state.clone()).await?;
        let mut releases_map = HashMap::with_capacity(self.state.crates.len());
        for cr in self.state.crates.iter() {
            let url = cr.repository.clone();
            let releases = fetch_releases(&state.client, &gh_secret, &url).await?;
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
            state: HandleResult { inner: result },
        })
    }
}

// type for crate name
pub struct HandleResult {
    inner: HashMap<String, String>,
}

impl Query<HandleResult> {
    pub fn take(self) -> HashMap<String, String> {
        self.state.inner
    }
}
