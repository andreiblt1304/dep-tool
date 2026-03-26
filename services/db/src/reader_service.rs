use protos::dbreader::{self, db_reader_server::DbReader};
use std::sync::Arc;
use tokio_stream::wrappers::ReceiverStream;
use tonic::Status;

use tokio::sync::Mutex;
use tokio_postgres::NoTls;

pub struct ReaderService {
    client: Arc<Mutex<tokio_postgres::Client>>,
}

impl ReaderService {
    pub async fn new() -> Result<Self, tokio_postgres::Error> {
        let (client, connection) =
            tokio_postgres::connect("host=localhost user=deptool password=deptool", NoTls).await?;

        tokio::spawn(async move {
            if let Err(e) = connection.await {
                eprintln!("connection error: {}", e);
            }
        });

        Ok(Self {
            client: Arc::new(Mutex::new(client)),
        })
    }
}

#[tonic::async_trait]
impl DbReader for ReaderService {
    type ReadStreamStream = ReceiverStream<Result<dbreader::Release, tonic::Status>>;

    async fn read_one(
        &self,
        request: tonic::Request<dbreader::Version>,
    ) -> Result<tonic::Response<dbreader::Release>, Status> {
        todo!()
    }

    async fn read_stream(
        &self,
        request: tonic::Request<dbreader::Versions>,
    ) -> std::result::Result<tonic::Response<Self::ReadStreamStream>, tonic::Status> {
        todo!()
    }
}
