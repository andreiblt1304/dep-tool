use api::{
    cli::Cli, config::AppConfig, error::AppResult, github::release::Version, state::AppState,
    vault::get_gh_secret,
};
use axum::http::response;
use protos::{
    dbreader::db_reader_client::DbReaderClient,
    dbwriter::{Release, db_writer_client::DbWriterClient},
};
use tokio_stream::StreamExt;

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
    let request_2 = tonic::Request::new(Release {
        version: "v2.0.0".to_string(),
        date: "24.03.2024".to_string(),
        notes: "TestToday".to_string(),
    });
    let request_3 = tonic::Request::new(Release {
        version: "v3.0.0".to_string(),
        date: "24.03.2024".to_string(),
        notes: "TestToday".to_string(),
    });

    let response = writer_client.write(request).await.unwrap();
    println!("WRITE RESPONSE 1={:?}", response.into_inner());
    let response = writer_client.write(request_2).await.unwrap();
    println!("WRITE RESPONSE 2={:?}", response.into_inner());
    let response = writer_client.write(request_3).await.unwrap();
    println!("WRITE RESPONSE 3={:?}", response.into_inner());

    let mut reader_client = DbReaderClient::connect(addr).await.unwrap();

    let request = tonic::Request::new(protos::dbreader::Version {
        number: "v1.0.0".to_string(),
    });

    let response = reader_client.read_one(request).await.unwrap();

    println!("READ RESPONSE={:?}", response.into_inner());

    let request = tonic::Request::new(protos::dbreader::Versions {
        numbers: "v1.0.0;v2.0.0;v3.0.0".to_string(),
    });

    let response = reader_client.read_stream(request).await.unwrap();
    let mut inner_response = response.into_inner();

    while let Some(release) = inner_response.next().await {
        println!("READ STREAM RESPONSE={:?}", release);
    }

    Ok(())
}
