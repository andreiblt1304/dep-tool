use serde::Deserialize;
use std::collections::HashMap;

use crate::{
    error::{AppError, AppResult},
    state::AppState,
};

pub const VAULT_GH_PATH: &str = "/v1/secret/data/deptool";
pub const GH_SECRET: &str = "gh";

#[derive(Deserialize, Debug)]
pub struct VaultData {
    pub data: HashMap<String, String>,
}

#[derive(Deserialize, Debug)]
pub struct VaultResponse {
    pub data: VaultData,
}

async fn fetch_gh_api_key(state: &AppState) -> AppResult<VaultData> {
    let url = format!("{}{}", state.vault_addr, VAULT_GH_PATH);
    let response = state
        .client
        .get(url)
        .header("X-Vault-Token", &state.vault_token)
        .send()
        .await
        .map_err(|_| AppError::new("Err at Vault secrets request"))?;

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

pub async fn get_gh_secret(state: &AppState) -> AppResult<String> {
    if let Ok(Some(gh_secret)) = cache_get(state, GH_SECRET).await {
        return Ok(gh_secret);
    }

    let vault_data = fetch_gh_api_key(state).await?;
    save_to_cache(state, &vault_data).await?;

    let gh_secret = vault_data.data.get(GH_SECRET);

    Ok(gh_secret.cloned().unwrap())
}

async fn cache_get(state: &AppState, key: &str) -> AppResult<Option<String>> {
    let cache = state
        .secrets
        .read()
        .map_err(|_| AppError::new("Err at locking state during cache_get"))?;

    Ok(cache.get(key).cloned())
}

async fn save_to_cache(state: &AppState, data: &VaultData) -> AppResult<()> {
    let mut cache = state
        .secrets
        .write()
        .map_err(|_| AppError::new("Err at reading state"))?;

    for (k, v) in data.data.iter() {
        cache.insert(k.clone(), v.clone());
    }

    Ok(())
}
