use serde::Deserialize;
use std::collections::HashMap;

use crate::{
    error::{AppError, AppResult},
    state::AppState,
};

pub const VAULT_GH_PATH: &str = "/v1/secret/data/dep-tool";
pub const GH_SECRET: &str = "gh";

#[derive(Deserialize, Debug)]
pub struct VaultData {
    pub data: HashMap<String, String>,
}

#[derive(Deserialize, Debug)]
pub struct VaultResponse {
    pub data: VaultData,
}

pub trait VaultSecret {
    type Value;
    const KEY: &str;

    fn parse(raw: String) -> AppResult<Self::Value>;
}

pub struct GithubSecret;
impl VaultSecret for GithubSecret {
    type Value = String;
    const KEY: &str = "gh";

    fn parse(raw: String) -> AppResult<Self::Value> {
        Ok(raw)
    }
}

pub struct OpenAiSecret {}

impl VaultSecret for OpenAiSecret {
    type Value = String;
    const KEY: &str = "openai";

    fn parse(raw: String) -> AppResult<Self::Value> {
        Ok(raw)
    }
}

pub async fn get_secret<S: VaultSecret>(state: &AppState) -> AppResult<S::Value> {
    let cache_key = S::KEY;
    if let Ok(secret) = cache_get(state, cache_key).await {
        return S::parse(secret);
    }

    let vault_data = fetch_secrets(state).await?;
    save_to_cache(state, &vault_data).await?;

    let secret = vault_data.data.get(cache_key);

    S::parse(secret.cloned().unwrap())
}

async fn fetch_secrets(state: &AppState) -> AppResult<VaultData> {
    let url = format!("{}{}", state.vault_addr, VAULT_GH_PATH);
    let response = state
        .client
        .get(url)
        .header("X-Vault-Token", &state.vault_token)
        .send()
        .await
        .map_err(|e| AppError::new(format!("Err at Vault secrets request: {}", e)))?;

    let status_code = response.status();
    let json = response
        .json::<VaultResponse>()
        .await
        .map_err(|_| AppError::new("Err at parsing Vault as JSON"));

    json.map(|body| body.data).map_err(|e| {
        AppError::new(format!(
            "Err at parsing Vault response, {}, {}",
            status_code, e
        ))
    })
}

async fn cache_get(state: &AppState, key: &str) -> AppResult<String> {
    let cache = state
        .secrets
        .read()
        .await
        .get(key)
        .cloned()
        .ok_or_else(|| AppError::new("Err at locking state during cache_get"))?;

    Ok(cache)
}

async fn save_to_cache(state: &AppState, data: &VaultData) -> AppResult<()> {
    let mut cache = state.secrets.write().await;

    for (k, v) in data.data.iter() {
        cache.insert(k.clone(), v.clone());
    }

    Ok(())
}
