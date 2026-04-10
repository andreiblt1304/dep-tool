use std::{
    collections::{HashMap, VecDeque},
    io::{BufReader, BufWriter, Read, Write},
    net::TcpStream,
    process::Output,
    str::FromStr,
};

#[repr(u8)]
pub enum Tool {
    Inspect,
    Info,
    Invalid,
}

impl Tool {
    fn as_str(&self) -> &str {
        match self {
            Tool::Inspect => "inspect",
            Tool::Info => "info",
            Tool::Invalid => "invalid",
        }
    }
}

impl FromStr for Tool {
    type Err = Self;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "inspect" => Ok(Tool::Inspect),
            "info" => Ok(Tool::Info),
            _ => Err(Tool::Invalid),
        }
    }
}

use std::fmt::{self, Display};

pub type ClientResult<T> = Result<T, ClientError>;

#[derive(Debug, PartialEq)]
pub struct ClientError {
    message: String,
}

impl ClientError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl Display for ClientError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

fn main() -> ClientResult<()> {
    let mut stream = TcpStream::connect("127.0.0.1:7878")
        .map_err(|e| ClientError::new(format!("Error at connecting to API addr {}", e)))?;

    let args = std::env::args().skip(1).collect::<Vec<String>>();
    let mut tasks = VecDeque::with_capacity(args.len());

    for arg in args.iter() {
        let command = match Tool::from_str(arg) {
            Ok(v) => v,
            Err(e) => panic!("{}", e.as_str()),
        };

        tasks.push_back(command);
    }

    let mut state = DepsState::default();
    let mut writer = BufWriter::new(stream);
    while let Some(task) = tasks.pop_front() {
        let mut outputs = Vec::with_capacity(args.len());
        match task {
            Tool::Inspect => {
                outputs.push(get_deps_by_depth(1).unwrap());
                outputs.into_iter().for_each(|o| state.parse_from_output(o));
                let written = state.write_inspect(&mut writer)?;
                println!("{written}");
                state.print_deps();
            }
            Tool::Info => {}
            Tool::Invalid => panic!("INVALID TASK"),
        }
    }

    let stream = writer.into_inner().unwrap();
    stream.shutdown(std::net::Shutdown::Write).unwrap();

    let mut reader = BufReader::new(stream);
    let mut output: Vec<u8> = Vec::new();
    let res = reader.read_to_end(&mut output).unwrap();
    output.retain(|b| *b != 0u8);
    println!("{res}");
    println!("{:?}", String::from_utf8(output.to_vec()).unwrap());

    Ok(())
}

fn get_deps_by_depth(depth: u32) -> Result<Output, std::io::Error> {
    std::process::Command::new("cargo")
        .args(["tree", "--depth", &depth.to_string()])
        .output()
}

#[derive(Default)]
pub struct DepsState {
    pub map: HashMap<String, String>,
}

impl DepsState {
    fn parse_from_output(&mut self, output: Output) {
        let output = String::from_utf8(output.stdout).unwrap();

        let mut split = output
            .split("\n")
            .skip(1)
            .map(trim_tree_syntax)
            .collect::<Vec<&str>>();
        split.retain(|s| !s.is_empty());

        split.iter().for_each(|s| {
            let (k, mut v) = parse_key_value(s);
            v = v.trim_start_matches('v');
            if self.map.contains_key(k) {
                panic!("Duplicate dep");
            }

            self.map.insert(k.to_string(), v.to_string());
        });
    }

    fn write_inspect(&self, writer: &mut BufWriter<TcpStream>) -> ClientResult<usize> {
        let mut prefix = (Tool::Inspect as u8).to_string();
        prefix.push('=');
        let mut content = "".to_string();
        for (k, v) in self.map.iter() {
            let mut concat = [k.as_str(), v.as_str()].join(",");
            concat.push(';');
            content.push_str(&concat);
        }

        let result = prefix + &content;
        let bytes = result.as_bytes();
        let written = writer
            .write(bytes)
            .map_err(|e| ClientError::new(format!("Error at writting to TCPStream, {}", e)))?;

        Ok(written)
    }

    fn print_deps(&self) {
        for (k, v) in self.map.iter() {
            println!("{} -> {}", k, v);
        }
    }
}

fn trim_tree_syntax(output: &str) -> &str {
    output.trim_start_matches([' ', '│', '├', '└', '─'])
}

fn parse_key_value(trimmed: &str) -> (&str, &str) {
    let split = trimmed.split(" ").collect::<Vec<&str>>();

    if split.len() > 2 {
        panic!("Invalid key value pair")
    }

    (split.first().unwrap(), split.last().unwrap())
}

#[cfg(test)]
mod test {
    use crate::trim_tree_syntax;

    #[test]
    fn test_version_parsing() {
        let version = "└└└└v1.2.3";

        let trimmed = trim_tree_syntax(version);

        assert_eq!(trimmed, "1.2.3");
    }
}
