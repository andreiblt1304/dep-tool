use std::str::FromStr;

use tool::Tool;

use crate::error::{AppError, AppResult};

#[derive(Debug)]
pub struct Dependency {
    pub name: String,
    pub version: String,
}

impl Dependency {
    fn from_str(raw: &str) -> AppResult<Self> {
        match raw.split(':').collect::<Vec<&str>>().as_slice() {
            [name, version] if !name.is_empty() && !version.is_empty() => Ok(Self {
                name: name.to_string(),
                version: version.to_string(),
            }),
            _ => Err(AppError::new("Invalid format of dependency key value")),
        }
    }
}

pub(crate) fn parse_request_line(raw_line: String) -> AppResult<ParsedLine> {
    Ok(Parsing::new(raw_line).split_by_eq()?.parse()?.take())
}

trait ParsingStep {}

struct Parsing<P: ParsingStep> {
    inner: P,
}

struct RawLine(String);
impl ParsingStep for RawLine {}

impl Parsing<RawLine> {
    fn new(raw_line: String) -> Self {
        Self {
            inner: RawLine(raw_line),
        }
    }

    fn split_by_eq(self) -> AppResult<Parsing<Split>> {
        let mut split = self
            .inner
            .0
            .split('=')
            .map(|segment| segment.to_string())
            .collect::<Vec<String>>();
        split.retain(|segment| !segment.is_empty());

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

        for raw_line in raw_deps.split('|') {
            if raw_line.is_empty() {
                continue;
            }

            for raw_dep in raw_line.split(';') {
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
pub(crate) struct ParsedLine {
    pub(crate) tool: Tool,
    pub(crate) deps: Vec<Dependency>,
}
impl ParsingStep for ParsedLine {}

impl Parsing<ParsedLine> {
    fn take(self) -> ParsedLine {
        self.inner
    }
}
