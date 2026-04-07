use std::{collections::HashMap, process::Output};

fn main() {
    std::env::set_current_dir(".").unwrap();
    let command = std::process::Command::new("cargo")
        .args(["tree", "--depth", "1"])
        .output()
        .unwrap();

    let mut state = DepsState::default();

    state.parse_from_output(command);
    state.print_deps();
}

#[derive(Default)]
pub struct DepsState {
    pub deps: HashMap<String, String>,
}

impl DepsState {
    fn parse_from_output(&mut self, command: Output) {
        let output = String::from_utf8(command.stdout).unwrap();

        let mut split = output
            .split("\n")
            .skip(1)
            .map(trim_tree_syntax)
            .collect::<Vec<&str>>();
        split.retain(|s| !s.is_empty());

        split.iter().for_each(|s| {
            let (k, v) = parse_key_value(s);
            if self.deps.contains_key(k) {
                panic!("Duplicate dep");
            }

            self.deps.insert(k.to_string(), v.to_string());
        });
    }

    fn print_deps(&self) {
        for (k, v) in self.deps.iter() {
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
