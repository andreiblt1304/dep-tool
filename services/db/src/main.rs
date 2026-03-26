use db::{reader_service::ReaderService, writer_service::WriterService};
use protos::{dbreader::db_reader_server::DbReaderServer, dbwriter};
use tonic::transport::{Error, Server};

use dbwriter::db_writer_server::DbWriterServer;

// TODO: add DbResult struct
#[tokio::main]
async fn main() -> Result<(), Error> {
    let addr = "127.0.0.1:50051".parse().unwrap();
    let writer_service = WriterService::new().await.unwrap();
    let reader_service = ReaderService::new().await.unwrap();

    println!("WriterService listening on {addr}");
    println!("ReaderService listening on {addr}");

    Server::builder()
        .add_service(DbWriterServer::new(writer_service))
        .add_service(DbReaderServer::new(reader_service))
        .serve(addr)
        .await?;

    Ok(())
}
