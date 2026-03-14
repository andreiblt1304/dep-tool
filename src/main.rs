use std::collections::HashMap;

use dep_tool::{
    config::AppConfig, error::AppResult, github::fetch_tags, state::AppState, vault::get_gh_secret,
};
use serde::Deserialize;

const REACT_URL: &str = "https://registry.npmjs.org/react";
const REACT_BASE_URL: &str = "/repos/facebook/react";

#[derive(Deserialize, Debug)]
struct Package {
    name: String,
    versions: HashMap<String, VersionInfo>,
}

#[derive(Deserialize, Debug)]
struct VersionInfo {
    version: String,
}

#[tokio::main]
async fn main() -> AppResult<()> {
    let config = AppConfig::from_env();
    let client = reqwest::Client::new();
    let state = AppState::new(client, config.vault_addr, config.vault_token);
    let gh_secret = get_gh_secret(&state).await?;
    let tags = fetch_tags(&state.client, gh_secret, REACT_BASE_URL).await?;

    println!("{:?}", tags);

    Ok(())
}
