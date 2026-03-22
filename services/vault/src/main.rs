use vault::{
    config::VaultConfig,
    error::{VaultError, VaultResult},
    state::VaultState,
};

#[tokio::main]
async fn main() -> VaultResult<()> {
    let client = reqwest::Client::new();
    let config = VaultConfig::from_env();
    let state = VaultState::new(client, config.vault_addr, config.vault_token);

    assert!(!state.vault_token.is_empty());

    Ok(())
}
