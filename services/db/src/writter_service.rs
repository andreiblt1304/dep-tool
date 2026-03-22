use tonic::Status;

use crate::writter_service::writer::{Receit, Release, db_writer_server::DbWriter};
pub mod writer {
    tonic::include_proto!("dbwriter");
}

#[derive(Default)]
pub struct WriterService;

#[tonic::async_trait]
impl DbWriter for WriterService {
    async fn write(
        &self,
        request: tonic::Request<Release>,
    ) -> Result<tonic::Response<Receit>, Status> {
        println!(
            "Got request to write to DB from {:?}",
            request.remote_addr()
        );
        todo!()
    }
}
