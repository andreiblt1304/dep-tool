pub mod vault {
    tonic::include_proto!("vault");
}

#[derive(Default)]
pub struct VaultServer;
