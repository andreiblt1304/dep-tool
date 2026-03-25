use std::{env, fs};

pub const DEFAULT_VAULT_ADDR: &str = "http://127.0.0.1:8200";
pub const VAULT_OPENAI_PATH: &str = "/v1/secret/data/openai";
pub const OPENAI_RESPONSES_URL: &str = "https://api.openai.com/v1/responses";
pub const OPENAI_API_KEY_FIELD: &str = "OPENAI_API_KEY";
pub const SERVER_ADDR: &str = "0.0.0.0:3000";
pub const GRPC_SERVER_ADDR: &str = "0.0.0.0:50051";
pub const SECRET_CACHE_LOCK_ERR: &str = "secret cache unavailable";

pub struct AppConfig {
    pub vault_addr: String,
    pub vault_token: String,
}

impl AppConfig {
    pub fn from_env() -> Self {
        load_dotenv();

        let vault_addr = env::var("VAULT_ADDR").unwrap_or_else(|_| DEFAULT_VAULT_ADDR.into());
        let vault_token = env::var("VAULT_TOKEN").expect("VAULT_TOKEN not set");

        Self {
            vault_addr,
            vault_token,
        }
    }
}

fn load_dotenv() {
    if let Ok(content) = fs::read_to_string("../../.env") {
        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            if let Some(eq) = line.find('=') {
                let key = &line[..eq].trim();
                let val = &line[eq + 1..].trim();
                // Safe here because this runs at startup before task concurrency begins.
                unsafe {
                    env::set_var(key, val);
                }
            }
        }
    }
}
