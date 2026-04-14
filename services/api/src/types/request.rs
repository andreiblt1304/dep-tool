use std::{
    io::{BufRead, BufReader},
    net::TcpStream,
};

use tool::Tool;

use crate::{
    error::{AppError, AppResult},
    types::parsing::{ParsedLine, parse_request_line},
};

pub struct RequestHandler<R: RequestState> {
    state: R,
}
pub trait RequestState {}

pub struct Exec;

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
impl RequestState for Exec {}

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

impl RequestHandler<Parse> {
    pub fn handle(self) -> AppResult<RequestHandler<Exec>> {
        let req = self.state.line;
        match req.tool {
            Tool::Inspect => {
                // check crates to validate
                // check gh for release notes
                // use agent for summary
            }
            Tool::Info => {}
            Tool::Invalid => {}
        }
        todo!()
    }
}

pub struct Parse {
    line: ParsedLine,
}
