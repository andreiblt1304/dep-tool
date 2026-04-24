use std::{collections::HashMap, sync::Arc, thread};

use crate::{
    error::{AppError, AppResult, HandlerError},
    pipeline::parsing::ParsedLine,
    registry::{
        crates::{CrateInfo, CratesIOResponse},
        github::{ReleaseData, fetch_releases},
    },
    state::AppState,
    vault::{GithubSecret, get_secret},
};
const CRATES_URL: &str = "https://crates.io/api/v1/crates";

pub struct Query<S> {
    input: ParsedLine,
    state: S,
}

fn fetch_crate(crate_name: &str) -> AppResult<CratesIOResponse> {
    use AppError::Handler;
    use HandlerError as HE;
    let url = CRATES_URL.to_string() + "/" + crate_name;

    ureq::get(&url)
        .header("User-Agent", "dep-tool")
        .call()
        .map_err(|e| Handler(HE::FetchError(e.to_string())))?
        .body_mut()
        .read_json::<CratesIOResponse>()
        .map_err(|e| Handler(HE::ParseError(e.to_string())))
}

pub struct Crates;
impl Query<Crates> {
    pub fn new(input: ParsedLine) -> Self {
        Self {
            input,
            state: Crates,
        }
    }

    pub fn query_crates(self) -> AppResult<Query<Github>> {
        let mut crates = Vec::with_capacity(self.input.deps.len());
        for chunk in self.input.deps.chunks(4) {
            let batch = thread::scope(|scope| {
                let mut handles = Vec::with_capacity(chunk.len());

                for dep in chunk {
                    handles.push(scope.spawn(move || fetch_crate(&dep.name)));
                }

                let mut batch = Vec::with_capacity(chunk.len());
                for handle in handles {
                    batch.push(CrateInfo::new_from_res(handle.join().unwrap()?));
                }

                Ok::<Vec<CrateInfo>, AppError>(batch)
            })?;

            crates.extend(batch);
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
    pub fn query_github(self, state: Arc<AppState>) -> AppResult<Query<HandleResult>> {
        let gh_secret = get_secret::<GithubSecret>(&state.clone())?;
        let mut release_info = HashMap::with_capacity(self.state.crates.len());
        for chunk in self.state.crates.chunks(4) {
            let batch = thread::scope(|scope| {
                let mut handles = Vec::with_capacity(chunk.len());

                for crate_info in chunk {
                    let new_arc = gh_secret.clone();
                    handles
                        .push(scope.spawn(move || fetch_releases(new_arc, &crate_info.repository)));
                }
                let mut batch = HashMap::<String, Vec<ReleaseData>>::with_capacity(chunk.len());
                for (handle, crate_info) in handles.into_iter().zip(chunk) {
                    batch
                        .entry(crate_info.name.clone())
                        .or_default()
                        .extend(handle.join().unwrap()?)
                }

                Ok::<HashMap<String, Vec<ReleaseData>>, AppError>(batch)
            })?;

            for (k, v) in batch {
                release_info.insert(k, v);
            }
        }

        let mut result = HashMap::with_capacity(self.state.crates.len());
        for (name, releases) in release_info {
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
