use std::collections::HashMap;

use dep_tool::{config::AppConfig, error::AppResult, state::AppState, vault::get_gh_secret};
use serde::Deserialize;

const REACT_URL: &str = "https://registry.npmjs.org/react";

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

    Ok(())
}
