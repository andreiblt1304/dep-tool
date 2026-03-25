use db::writer_service::WriterService;
use protos::dbwriter;
use tonic::transport::{Error, Server};

use dbwriter::db_writer_server::DbWriterServer;

// TODO: add DbResult struct
#[tokio::main]
async fn main() -> Result<(), Error> {
    let addr = "127.0.0.1:50051".parse().unwrap();
    let writer_service = WriterService::new().await.unwrap();

    println!("WriterService listening on {addr}");

    Server::builder()
        .add_service(DbWriterServer::new(writer_service))
        .serve(addr)
        .await?;

    Ok(())
}
