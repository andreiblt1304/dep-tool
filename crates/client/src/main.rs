use std::{
    collections::{HashMap, VecDeque},
    process::Output,
    str::FromStr,
};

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

fn main() {
    let args = std::env::args().skip(1).collect::<Vec<String>>();
    let mut tasks = VecDeque::with_capacity(args.len());

    for arg in args.iter() {
        let command = match Tool::from_str(arg) {
            Ok(v) => v,
            Err(e) => panic!("{}", e.as_str()),
        };

        tasks.push_back(command);
    }

    let mut outputs = Vec::with_capacity(args.len());
    while let Some(task) = tasks.pop_front() {
        match task {
            Tool::Inspect => outputs.push(get_deps_by_depth(1).unwrap()),
            Tool::Info => {}
            Tool::Invalid => panic!("INVALID TASK"),
        }
    }

    let mut state = DepsState::default();

    outputs.into_iter().for_each(|o| state.parse_from_output(o));
    state.print_deps();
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
            let (k, v) = parse_key_value(s);
            if self.map.contains_key(k) {
                panic!("Duplicate dep");
            }

            self.map.insert(k.to_string(), v.to_string());
        });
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
