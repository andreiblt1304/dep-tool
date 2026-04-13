use std::{
    io::{BufRead, BufReader},
    net::TcpStream,
    str::FromStr,
};

use tool::Tool;

use crate::error::{AppError, AppResult};

struct Request<R: RequestState> {
    state: R,
}

trait RequestState {}

struct Handled;

struct Init {}

impl Request<Init> {
    fn from_reader(self, reader: BufReader<TcpStream>) -> AppResult<Request<Raw>> {
        let Some(read_lines) = reader.lines().next() else {
            return Err(AppError::new("Empty request"));
        };

        match read_lines {
            Ok(lines) => Ok(Request { state: Raw(lines) }),
            Err(_) => Err(AppError::new("Error at reading request")),
        }
    }
}

impl RequestState for Init {}
impl RequestState for Raw {}
impl RequestState for Parsed {}
impl RequestState for Handled {}

struct Raw(String);

impl Request<Raw> {
    fn parse(self) -> AppResult<Request<Parsed>> {
        // tool -> [deps]
        todo!()
    }
}

struct Parsed {
    tool: Tool,
    deps: Vec<Dependency>,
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

struct RawLine(String);
impl ParsingStep for RawLine {}

impl Parsing<RawLine> {
    fn split_by_eq(self) -> AppResult<Split> {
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
            2 => Ok(Split((tool_raw, deps_raw))),
            _ => Err(AppError::new("Invalid result of split")),
        }
    }
}

struct Split((String, String));
impl ParsingStep for Split {}

impl Parsing<Split> {
    fn parse(self) -> AppResult<ParsedLine> {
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

        Ok(ParsedLine { tool, deps })
    }
}

struct ParsedLine {
    tool: Tool,
    deps: Vec<Dependency>,
}
impl ParsingStep for ParsedLine {}
