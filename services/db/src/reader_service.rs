use protos::dbreader::{self, db_reader_server::DbReader};
use std::sync::Arc;
use tokio_stream::wrappers::ReceiverStream;
use tonic::{Response, Status};

use tokio::sync::{Mutex, mpsc};
use tokio_postgres::NoTls;

use crate::db_reader::Reader;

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
        println!("Got Read request");
        let mut reader = Reader::new(self.client.clone());
        let res = match reader.db_read(request.into_inner().number).await {
            Ok(v) => v,
            Err(e) => return Err(Status::new(tonic::Code::Internal, e)),
        };

        Ok(res.first().cloned().unwrap().into())
    }

    async fn read_stream(
        &self,
        request: tonic::Request<dbreader::Versions>,
    ) -> Result<tonic::Response<Self::ReadStreamStream>, tonic::Status> {
        let mut reader = Reader::new(self.client.clone());
        let res = match reader.db_read(request.into_inner().numbers).await {
            Ok(v) => v,
            Err(e) => return Err(Status::new(tonic::Code::Internal, e)),
        };

        let (tx, rx) = mpsc::channel(res.len());

        tokio::spawn(async move {
            for release in res {
                match tx.send(Ok(release)).await {
                    Ok(_) => {}
                    Err(_) => break,
                }
            }
        });

        Ok(Response::new(ReceiverStream::new(rx)))
    }
}
