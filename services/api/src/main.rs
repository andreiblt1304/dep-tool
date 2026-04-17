use std::sync::Arc;

use api::{
    config::AppConfig,
    error::{AppError, AppResult},
    pipeline::{agent::AgentRequest, request::RequestHandler},
    state::AppState,
};
use tokio::{
    io::{AsyncWriteExt, BufReader},
    net::{TcpListener, TcpStream},
};

#[tokio::main]
async fn main() -> AppResult<()> {
    let req_client = reqwest::Client::new();
    let app_config = AppConfig::from_env();
    let app_state = AppState::new(req_client, app_config.vault_addr, app_config.vault_token);
    let listener = TcpListener::bind("127.0.0.1:7878")
        .await
        .map_err(|_| AppError::new("Error at binding TCP listener"))?;
    println!("Server bind to 127.0.0.1:7878");

    let arc = Arc::new(app_state);

    loop {
        let (stream, _) = listener
            .accept()
            .await
            .map_err(|e| AppError::new(format!("Error at stream parsing, {}", e)))?;

        let new_arc = arc.clone();
        tokio::spawn(async move {
            if let Err(e) = handle_connection(new_arc, stream).await {
                println!("{}", e);
            }
        });
    }
}

// TODO: maybe connect all the typestates into generic APIState
async fn handle_connection(state: Arc<AppState>, stream: TcpStream) -> AppResult<()> {
    let connection = stream.peer_addr().unwrap();
    log::info!("Handling {}", connection);
    let (read_half, mut write_half) = stream.into_split();
    let mut buf_reader = BufReader::new(read_half);
    let response = RequestHandler::from_reader(&mut buf_reader)
        .await?
        .parse()?
        .handle(state.clone())
        .await?
        .as_string();
    let agent_response = AgentRequest::init(response, state.clone())
        .handle_result()
        .await?
        .response();

    write_half
        .write_all(agent_response.as_bytes())
        .await
        .map_err(|e| AppError::new(format!("Error at writing stream: {}", e)))
}
