use api::{cli::Cli, config::AppConfig, error::AppResult, state::AppState, vault::get_gh_secret};
use clap::Parser;
use protos::dbwriter::{Release, db_writer_client::DbWriterClient};

const REACT_BASE_URL: &str = "/repos/facebook/react";

#[tokio::main]
async fn main() -> AppResult<()> {
    //let cli = Cli::parse();
    env_logger::init();
    let config = AppConfig::from_env();
    let client = reqwest::Client::new();
    let state = AppState::new(client, config.vault_addr.clone(), config.vault_token);
    let gh_secret = get_gh_secret(&state).await?;

    let addr = "http://127.0.0.1:50051";
    let mut writer_client = DbWriterClient::connect(addr).await.unwrap();

    println!("Connected to grpc");

    let request = tonic::Request::new(Release {
        version: "v1.0.0".to_string(),
        date: "24.03.2024".to_string(),
        notes: "TestToday".to_string(),
    });

    let response = writer_client.write(request).await.unwrap();

    println!("RESPONSE={:?}", response.into_inner());

    Ok(())
}
