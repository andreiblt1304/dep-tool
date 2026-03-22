use tonic::{Request, Response, Status};

use crate::vault_grpc::secret_passer::{Key, Value, secret_passer_server::SecretPasser};
pub mod secret_passer {
    tonic::include_proto!("vault");
}

#[derive(Default)]
pub struct VaultServer;

#[tonic::async_trait]
impl SecretPasser for VaultServer {
    async fn get_secrets(&self, request: Request<Key>) -> Result<Response<Value>, Status> {
        println!("Got a request from {:?}", request.remote_addr());
        let reply = secret_passer::Value {
            value: "Test".to_string(),
        };

        Ok(Response::new(reply))
    }
}
