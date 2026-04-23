use std::{
    io::{BufReader, Write},
    net::{TcpListener, TcpStream},
    sync::Arc,
};

use ApiError as AE;
use AppError::Api;
use api::{
    config::AppConfig,
    error::{ApiError, AppError, AppResult},
    pipeline::{agent::AgentRequest, request::RequestHandler},
    state::AppState,
    threads::ThreadPool,
};

fn main() -> AppResult<()> {
    let app_config = AppConfig::from_env();
    let app_state = AppState::new(app_config.vault_addr, app_config.vault_token);
    let listener = TcpListener::bind("127.0.0.1:7878").map_err(|_| Api(AE::TcpBinding))?;
    let pool = ThreadPool::new();
    println!("Server bind to 127.0.0.1:7878");

    let arc_state = Arc::new(app_state);

    for stream in listener.incoming() {
        let stream = stream.unwrap();

        let arc_state = arc_state.clone();
        pool.execute(move || {
            if let Err(e) = handle_connection(arc_state, stream) {
                println!("{}", e);
            }
        });
    }

    Ok(())
}

fn handle_connection(state: Arc<AppState>, mut stream: TcpStream) -> AppResult<()> {
    let connection = stream.peer_addr().unwrap();
    log::info!("Handling {}", connection);
    let mut buf_reader = BufReader::new(&mut stream);
    let response = RequestHandler::from_reader(&mut buf_reader)?
        .parse()?
        .handle(state.clone())?
        .as_string();
    let agent_response = AgentRequest::init(response, state.clone())
        .handle_result()?
        .response();

    stream
        .write_all(agent_response.as_bytes())
        .map_err(|e| Api(AE::StreamWriting(e.to_string())))
}
