use std::sync::Arc;

use tokio::sync::Mutex;
use tokio_postgres::NoTls;
use tonic::Status;

use crate::{
    db_writer::Writer,
    writer_service::writer::{Receit, Release, db_writer_server::DbWriter},
};

pub mod writer {
    tonic::include_proto!("dbwriter");
}

pub struct WriterService {
    client: Arc<tokio::sync::Mutex<tokio_postgres::Client>>,
}

impl WriterService {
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
impl DbWriter for WriterService {
    async fn write(
        &self,
        request: tonic::Request<Release>,
    ) -> Result<tonic::Response<Receit>, Status> {
        let releases = request.into_inner();
        let mut writer = Writer::new(self.client.clone());
        let res = match writer.db_write(vec![releases]).await {
            Ok(v) => v,
            Err(e) => return Err(Status::new(tonic::Code::Internal, "Err at writing in DB")),
        };

        let response = Receit { ok: true };

        Ok(response.into())
    }
}
