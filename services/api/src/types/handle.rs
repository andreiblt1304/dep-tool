use tool::Tool;

use crate::{
    error::{AppError, AppResult},
    registry::crates::{CrateInfo, CratesIOResponse},
    types::parsing::Dependency,
};
const CRATES_URL: &str = "https://crates.io/api/v1/crates";

pub struct Query<S> {
    input: ReqInput,
    state: S,
}

pub struct ReqInput {
    tool: Tool,
    deps: Vec<Dependency>,
}

pub struct NeedCrates;
impl Query<NeedCrates> {
    fn new(input: ReqInput) -> Self {
        Self {
            input,
            state: NeedCrates,
        }
    }

    async fn execute(self, client: &reqwest::Client) -> AppResult<Query<NeedGithub>> {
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
            state: NeedGithub { crates },
        })
    }
}

pub struct NeedGithub {
    crates: Vec<CrateInfo>,
}

pub struct HandleTool {
    crates: Vec<CrateInfo>,
    releases: Vec<String>,
}
