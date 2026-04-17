use std::{
    io::BufReader,
    net::{TcpListener, TcpStream},
    sync::Arc,
};

use api::{
    config::AppConfig,
    error::{AppError, AppResult},
    state::AppState,
    types::{agent::AgentRequest, request::RequestHandler},
};

#[tokio::main]
async fn main() -> AppResult<()> {
    let req_client = reqwest::Client::new();
    let app_config = AppConfig::from_env();
    let app_state = AppState::new(req_client, app_config.vault_addr, app_config.vault_token);
    let listener = TcpListener::bind("127.0.0.1:7878")
        .map_err(|_| AppError::new("Error at binding TCP listener"))?;
    println!("Server bind to 127.0.0.1:7878");

    let arc = Arc::new(app_state);

    while let Some(stream) = listener.incoming().next() {
        let stream =
            stream.map_err(|e| AppError::new(format!("Error at stream parsing, {}", e)))?;

        let new_arc = arc.clone();
        tokio::spawn(async move {
            if let Err(e) = handle_connection(new_arc, stream).await {
                println!("{}", e);
            }
        });
    }

    Ok(())
}

async fn handle_connection(state: Arc<AppState>, mut stream: TcpStream) -> AppResult<()> {
    let buf_reader = BufReader::new(&stream);
    let response = RequestHandler::from_reader(buf_reader)?
        .parse()?
        .handle(state.clone())
        .await?
        .as_string();
    let agent_response = AgentRequest::init(response, state.clone())
        .handle_result()
        .await?
        .response();

    eprintln!("{:?}", agent_response);

    //stream
    //    .write_all(client_res.as_bytes())
    //    .map_err(|e| AppError::new(format!("Error at writing stream: {}", e)))
    //
    Ok(())
}
