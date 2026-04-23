use serde::Deserialize;
use std::{collections::HashMap, sync::Arc};

use crate::{
    error::{AppError, AppResult, VaultError},
    state::AppState,
};

use AppError::Vault as AppVaultErr;
use VaultError as VE;
pub const VAULT_GH_PATH: &str = "/v1/secret/data/deptool";
pub const GH_SECRET: &str = "gh";

#[derive(Debug)]
pub struct VaultData {
    pub data: HashMap<Arc<str>, Arc<str>>,
}

#[derive(Deserialize, Debug)]
pub struct RawVaultData {
    pub data: HashMap<String, String>,
}

#[derive(Deserialize, Debug)]
pub struct RawVaultResponse {
    pub data: RawVaultData,
}

pub trait VaultSecret {
    type Value;
    const KEY: &str;

    fn parse(raw: Arc<str>) -> AppResult<Self::Value>;
}

pub struct GithubSecret;
impl VaultSecret for GithubSecret {
    type Value = Arc<str>;
    const KEY: &str = "gh";

    fn parse(arc: Arc<str>) -> AppResult<Self::Value> {
        Ok(arc)
    }
}

pub struct OpenAiSecret {}

impl VaultSecret for OpenAiSecret {
    type Value = Arc<str>;
    const KEY: &str = "openai";

    fn parse(arc: Arc<str>) -> AppResult<Self::Value> {
        Ok(arc)
    }
}

pub fn get_secret<S: VaultSecret>(state: &AppState) -> AppResult<S::Value> {
    let cache_key = S::KEY;
    if let Ok(secret) = cache_get(state, cache_key) {
        return S::parse(secret);
    }

    let vault_data = fetch_secrets(state)?;
    save_to_cache(state, &vault_data)?;

    let secret = vault_data
        .data
        .get(cache_key)
        .cloned()
        .ok_or_else(|| AppVaultErr(VE::MissingSecret(cache_key.to_string())))?;

    S::parse(secret)
}

fn fetch_secrets(state: &AppState) -> AppResult<VaultData> {
    let url = format!("{}{}", state.vault_addr, VAULT_GH_PATH);
    let res = ureq::get(&url)
        .header("X-Vault-Token", &state.vault_token)
        .call()
        .map_err(|e| AppVaultErr(VE::SecretsFetch(e.to_string())))?
        .body_mut()
        .read_json::<RawVaultResponse>()
        .map(|body| body.data)
        .map_err(|e| AppVaultErr(VE::SecretsParse(e.to_string())))?;

    Ok(VaultData {
        data: res
            .data
            .into_iter()
            .map(|(k, v)| (Arc::<str>::from(k), Arc::<str>::from(v)))
            .collect(),
    })
}

// TODO: type for String
fn cache_get(state: &AppState, key: &str) -> AppResult<Arc<str>> {
    let cache = state
        .secrets
        .read()
        .unwrap()
        .get(key)
        .cloned()
        .ok_or_else(|| AppVaultErr(VE::CacheMiss(key.to_string())))?;

    Ok(cache)
}

fn save_to_cache(state: &AppState, data: &VaultData) -> AppResult<()> {
    let mut cache = state
        .secrets
        .write()
        .map_err(|e| AppVaultErr(VE::CacheWrite(e.to_string())))?;

    for (k, v) in data.data.iter() {
        cache.insert(k.clone(), v.clone());
    }

    Ok(())
}
