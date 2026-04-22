use std::{
    io::{BufReader, Write},
    net::{TcpListener, TcpStream},
    sync::Arc,
};

use ApiError::*;
use AppError::Api;
use api::{
    config::AppConfig,
    error::{ApiError, AppError, AppResult},
    pipeline::{agent::AgentRequest, request::RequestHandler},
    state::AppState,
};

fn main() -> AppResult<()> {
    let app_config = AppConfig::from_env();
    let app_state = AppState::new(app_config.vault_addr, app_config.vault_token);
    let listener = TcpListener::bind("127.0.0.1:7878").map_err(|_| Api(TcpBinding))?;
    println!("Server bind to 127.0.0.1:7878");

    let arc = Arc::new(app_state);

    let (mut stream, _) = listener
        .accept()
        .map_err(|e| Api(StreamParsing(e.to_string())))?;

    let new_arc = arc.clone();
    if let Err(e) = handle_connection(new_arc, &mut stream) {
        println!("{}", e);
    }

    Ok(())
}

// TODO: maybe connect all the typestates into generic APIState
fn handle_connection(state: Arc<AppState>, stream: &mut TcpStream) -> AppResult<()> {
    let connection = stream.peer_addr().unwrap();
    log::info!("Handling {}", connection);
    let mut buf_reader = BufReader::new(&mut *stream);
    let response = RequestHandler::from_reader(&mut buf_reader)?
        .parse()?
        .handle(state.clone())?
        .as_string();
    let agent_response = AgentRequest::init(response, state.clone())
        .handle_result()?
        .response();

    stream
        .write_all(agent_response.as_bytes())
        .map_err(|e| Api(StreamWriting(e.to_string())))
}
