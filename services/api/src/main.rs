use api::{
    cli::{self, Cli},
    config::AppConfig,
    error::{AppError, AppResult},
    github::{
        release::{compare_releases, fetch_releases},
        tag::fetch_tags,
    },
    state::AppState,
    vault::get_gh_secret,
};
use clap::Parser;
use log::info;

const REACT_BASE_URL: &str = "/repos/facebook/react";

#[tokio::main]
async fn main() -> AppResult<()> {
    let cli = Cli::parse();
    env_logger::init();
    let config = AppConfig::from_env();
    let client = reqwest::Client::new();
    let state = AppState::new(client, config.vault_addr.clone(), config.vault_token);
    let gh_secret = get_gh_secret(&state).await?;
    info!("vault setup completed for {}", config.vault_addr);

    let releases = fetch_releases(&state.client, &gh_secret, REACT_BASE_URL).await?;
    let res = compare_releases(&cli.first_param, &cli.second_param, &releases).await?;
    println!("{res}");
    //--> Use BuffWriter()

    Ok(())
}
