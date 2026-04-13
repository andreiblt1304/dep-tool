use std::{
    io::{BufRead, BufReader},
    net::TcpStream,
    str::FromStr,
};

use tool::Tool;

use crate::error::{AppError, AppResult};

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
        let line = Parsing::init(raw_line).split_by_eq()?.parse()?.take();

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

#[derive(Debug)]
pub struct Dependency {
    name: String,
    version: String,
}

impl Dependency {
    fn from_str(raw: &str) -> AppResult<Self> {
        let mut split = raw.split(":").collect::<Vec<&str>>();
        split.retain(|s| s.is_empty());

        match (split.first(), split.last()) {
            (Some(n), Some(v)) => Ok(Self {
                name: n.to_string(),
                version: v.to_string(),
            }),
            _ => Err(AppError::new("Invalid format of depdency key value")),
        }
    }
}

trait ParsingStep {}
struct Parsing<P: ParsingStep> {
    inner: P,
}

struct ParseStart;
impl ParsingStep for ParseStart {}

impl Parsing<ParseStart> {
    fn init(raw_line: String) -> Parsing<RawLine> {
        Parsing {
            inner: RawLine(raw_line),
        }
    }
}

struct RawLine(String);
impl ParsingStep for RawLine {}

impl Parsing<RawLine> {
    fn split_by_eq(self) -> AppResult<Parsing<Split>> {
        let mut split = self
            .inner
            .0
            .split("=")
            .map(|s| s.to_string())
            .collect::<Vec<String>>();
        split.retain(|s| !s.is_empty());

        let (tool_raw, deps_raw) = match (split.first().cloned(), split.last().cloned()) {
            (Some(tool), Some(deps)) => (tool, deps),
            _ => return Err(AppError::new("Invalid result of split")),
        };

        match split.len() {
            2 => Ok(Parsing {
                inner: Split((tool_raw, deps_raw)),
            }),
            _ => Err(AppError::new("Invalid result of split")),
        }
    }
}

struct Split((String, String));
impl ParsingStep for Split {}

impl Parsing<Split> {
    fn parse(self) -> AppResult<Parsing<ParsedLine>> {
        let (raw_tool, raw_deps) = self.inner.0;
        let tool = Tool::from_str(&raw_tool).map_err(|_| AppError::new("Invalid tool used"))?;
        let mut deps = Vec::new();
        for raw_line in raw_deps.split("|") {
            if raw_line.is_empty() {
                continue;
            }
            for raw_dep in raw_line.split(";") {
                if raw_dep.is_empty() {
                    continue;
                }
                deps.push(Dependency::from_str(raw_dep)?);
            }
        }

        Ok(Parsing {
            inner: ParsedLine { tool, deps },
        })
    }
}

#[derive(Debug)]
struct ParsedLine {
    tool: Tool,
    deps: Vec<Dependency>,
}
impl ParsingStep for ParsedLine {}

impl Parsing<ParsedLine> {
    fn take(self) -> ParsedLine {
        self.inner
    }
}
