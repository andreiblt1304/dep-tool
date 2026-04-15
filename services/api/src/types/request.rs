use std::{
    collections::HashMap,
    io::{BufRead, BufReader},
    net::TcpStream,
    sync::Arc,
};

use tokio::sync::Mutex;
use tool::Tool;

use crate::{
    error::{AppError, AppResult},
    state::AppState,
    types::{
        handle::Query,
        parsing::{ParsedLine, parse_request_line},
    },
};

pub struct RequestHandler<R: RequestState> {
    state: R,
}
pub trait RequestState {}

pub struct Init {}

impl RequestHandler<Init> {
    pub fn from_reader(reader: BufReader<&TcpStream>) -> AppResult<RequestHandler<Raw>> {
        let Some(read_lines) = reader.lines().next() else {
            return Err(AppError::new("Empty request"));
        };

        match read_lines {
            Ok(lines) => Ok(RequestHandler { state: Raw(lines) }),
            Err(_) => Err(AppError::new("Error at reading request")),
        }
    }
}

impl RequestState for Init {}
impl RequestState for Raw {}
impl RequestState for Parse {}
impl RequestState for ExecResult {}

pub struct Raw(String);

impl RequestHandler<Raw> {
    pub fn parse(self) -> AppResult<RequestHandler<Parse>> {
        let raw_line = self.state.0;
        let line = parse_request_line(raw_line)?;

        Ok(RequestHandler {
            state: Parse { line },
        })
    }
}

pub struct Parse {
    line: ParsedLine,
}
impl RequestHandler<Parse> {
    pub async fn handle(
        self,
        state: Arc<Mutex<AppState>>,
    ) -> AppResult<RequestHandler<ExecResult>> {
        let guard = state.lock().await;
        let req = self.state.line;
        match req.tool {
            Tool::Inspect => {
                let res = Query::new(req)
                    .query_crates(&guard.client)
                    .await?
                    .query_github(state.clone())
                    .await?
                    .take();

                return Ok(RequestHandler {
                    state: ExecResult { inner: res },
                });
            }
            // TODO: continue matching
            _ => {
                panic!()
            }
        }
    }
}

pub struct ExecResult {
    inner: HashMap<String, String>,
}
impl RequestHandler<ExecResult> {
    pub fn take(self) -> HashMap<String, String> {
        self.state.inner
    }
}
