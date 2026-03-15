use dep_tool::{
    config::AppConfig,
    error::AppResult,
    github::{release::fetch_releases, tag::fetch_tags},
    state::AppState,
    vault::get_gh_secret,
};

const _REACT_URL: &str = "https://registry.npmjs.org/react";
const REACT_BASE_URL: &str = "/repos/facebook/react";

#[tokio::main]
async fn main() -> AppResult<()> {
    let config = AppConfig::from_env();
    let client = reqwest::Client::new();
    let state = AppState::new(client, config.vault_addr, config.vault_token);
    let gh_secret = get_gh_secret(&state).await?;
    let _tags = fetch_tags(&state.client, &gh_secret, REACT_BASE_URL).await?;
    let _releases = fetch_releases(&state.client, &gh_secret, REACT_BASE_URL).await?;

    Ok(())
}
