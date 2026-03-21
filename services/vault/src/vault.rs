use std::collections::HashMap;

use serde::Deserialize;

use crate::{
    error::{VaultError, VaultResult},
    state::VaultState,
};

pub const DEFAULT_VAULT_ADDR: &str = "http://127.0.0.1:8200";
pub const VAULT_GH_PATH: &str = "/v1/secret/data/github";
pub const VAULT_KEY_VAR: &str = "VAULT_TOKEN";
const GH_SECRET: &str = "GH_API";

#[derive(Deserialize, Debug)]
pub struct VaultData {
    pub data: HashMap<String, String>,
}

#[derive(Deserialize, Debug)]
pub struct VaultResponse {
    pub data: VaultData,
}

async fn fetch_gh_api_key(state: &VaultState) -> VaultResult<VaultData> {
    let url = format!("{}{}", DEFAULT_VAULT_ADDR, VAULT_GH_PATH);
    let response = state
        .client
        .get(url)
        .header("X-Vault-Token", &state.vault_token)
        .send()
        .await
        .map_err(|_| VaultError::new("Err at Vault secrets request"))?;

    let status_code = response.status();
    let json = response
        .json::<VaultResponse>()
        .await
        .map_err(|_| VaultError::new("Err at parsing Vault as JSON"));

    json.map(|body| body.data)
        .map_err(|_| VaultError::new(format!("Err at parsing Vault response, {}", status_code)))
}

pub async fn get_gh_secret(state: &VaultState) -> VaultResult<String> {
    if let Ok(Some(gh_secret)) = cache_get(state, GH_SECRET).await {
        return Ok(gh_secret);
    }

    let vault_data = fetch_gh_api_key(state).await?;
    save_to_cache(state, &vault_data).await?;

    let gh_secret = vault_data.data.get(GH_SECRET);

    Ok(gh_secret.cloned().unwrap())
}

async fn cache_get(state: &VaultState, key: &str) -> VaultResult<Option<String>> {
    let cache = state
        .secrets
        .read()
        .map_err(|_| VaultError::new("Err at locking state during cache_get"))?;

    Ok(cache.get(key).cloned())
}

async fn save_to_cache(state: &VaultState, data: &VaultData) -> VaultResult<()> {
    let mut cache = state
        .secrets
        .write()
        .map_err(|_| VaultError::new("Err at reading state"))?;

    for (k, v) in data.data.iter() {
        cache.insert(k.clone(), v.clone());
    }

    Ok(())
}
