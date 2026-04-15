use reqwest::Client;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

pub type SecretCache = Arc<RwLock<HashMap<String, String>>>;

#[derive(Clone)]
pub struct AppState {
    pub client: Client,
    pub vault_addr: String,
    pub vault_token: String,
    pub secrets: SecretCache,
}

impl AppState {
    pub fn new(client: Client, vault_addr: String, vault_token: String) -> Self {
        Self {
            client,
            vault_addr,
            vault_token,
            secrets: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}
