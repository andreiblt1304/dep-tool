use clap::Parser;

#[derive(Parser)]
pub struct Cli {
    pub first_param: String,
    pub second_param: String,
}
