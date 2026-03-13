use core::error;
use std::collections::HashMap;

use reqwest::Client;
use serde::Deserialize;

const REACT_URL: &str = "https://registry.npmjs.org/react";

#[derive(Deserialize, Debug)]
struct Package {
    name: String,
    versions: HashMap<String, VersionInfo>,
}

#[derive(Deserialize, Debug)]
struct VersionInfo {
    name: String,
    version: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn error::Error>> {
    let client = Client::new();

    let result = client.get(REACT_URL).send().await?;
    let string = result.text().await?;

    let react_package = serde_json::from_str::<Package>(string.as_str()).unwrap();

    for (version, details) in react_package.versions {
        print!("{}, ", version);
    }

    Ok(())
}
