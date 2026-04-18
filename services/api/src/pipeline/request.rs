use AppError::Request;
use RequestError::*;
use std::{collections::HashMap, sync::Arc};

use tokio::io::{AsyncBufRead, AsyncBufReadExt};
use tool::Tool;

use crate::{
    error::{AppError, AppResult, RequestError},
    pipeline::{
        handle::Query,
        parsing::{ParsedLine, parse_request_line},
    },
    state::AppState,
};

pub struct RequestHandler<R: RequestState> {
    state: R,
}
pub trait RequestState {}

pub struct Init {}

impl RequestHandler<Init> {
    // TODO: use the buf reader arg
    pub async fn from_reader<R>(reader: &mut R) -> AppResult<RequestHandler<Raw>>
    where
        R: AsyncBufRead + Unpin,
    {
        let mut line = String::new();
        let bytes_read = reader
            .read_line(&mut line)
            .await
            .map_err(|e| Request(InvalidRequest(e.to_string())))?;

        if bytes_read == 0 {
            return Err(Request(EmptyRequest));
        }

        let line = line.trim_end_matches(&['\r', '\n'][..]).to_string();

        Ok(RequestHandler { state: Raw(line) })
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
    pub async fn handle(self, state: Arc<AppState>) -> AppResult<RequestHandler<ExecResult>> {
        let req = self.state.line;
        match req.tool {
            Tool::Inspect => {
                let res = Query::new(req)
                    .query_crates(&state.client)
                    .await?
                    .query_github(state.clone())
                    .await?
                    .take();

                Ok(RequestHandler {
                    state: ExecResult { inner: res },
                })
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
    pub fn as_string(self) -> String {
        let mut res = String::new();
        for (k, v) in self.state.inner {
            res.push_str(&format!("{}: {}", k, v));
            res.push('\n');
        }

        res
    }
}
