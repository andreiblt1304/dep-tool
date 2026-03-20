use clap::Parser;
use dep_tool::{
    cli::Cli,
    config::AppConfig,
    error::{AppError, AppResult},
    github::{
        release::{compare_releases, fetch_releases},
        tag::fetch_tags,
    },
    state::AppState,
    vault::get_gh_secret,
};
use log::info;

const _REACT_URL: &str = "https://registry.npmjs.org/react";
const REACT_BASE_URL: &str = "/repos/facebook/react";

#[tokio::main]
async fn main() -> AppResult<()> {
    let cli = Cli::parse();
    env_logger::init();
    let config = AppConfig::from_env();
    let client = reqwest::Client::new();
    let state = AppState::new(client, config.vault_addr, config.vault_token);
    let gh_secret = get_gh_secret(&state).await?;
    info!("setup completed");
    let toml = std::fs::read_to_string("Cargo.toml")
        .map_err(|e| AppError::new(format!("Did not find Cargo.toml file, {}", e)))?;

    for line in toml.lines() {
        if line.contains(&cli.first_param) || line.contains(&cli.second_param) {
            println!("{}", line);
        }
    }

    let _tags = fetch_tags(&state.client, &gh_secret, REACT_BASE_URL).await?;
    let releases = fetch_releases(&state.client, &gh_secret, REACT_BASE_URL).await?;
    // let res = compare_releases(&cli.first_param, &cli.second_param, &releases).await?;
    // println!("{res}");
    //--> Use BuffWriter()

    Ok(())
}
