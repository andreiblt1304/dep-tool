use std::collections::HashMap;
use std::sync::{Arc, RwLock};

pub type SecretCache = Arc<RwLock<HashMap<Arc<str>, Arc<str>>>>;

#[derive(Clone)]
pub struct AppState {
    pub vault_addr: String,
    pub vault_token: String,
    pub secrets: SecretCache,
}

impl AppState {
    pub fn new(vault_addr: String, vault_token: String) -> Self {
        Self {
            vault_addr,
            vault_token,
            secrets: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}
