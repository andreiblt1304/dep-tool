use std::sync::Arc;

use tokio::sync::Mutex;
use tokio_postgres::{NoTls, types::ToSql};
use tonic::Status;

use crate::writer_service::writer::{Receit, Release, db_writer_server::DbWriter};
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

    pub async fn db_write(
        &mut self,
        releases: Vec<Release>,
    ) -> Result<Vec<tokio_postgres::Row>, tokio_postgres::Error> {
        let guard = self.client.lock().await;
        let mut query = "INSERT INTO Releases (version, date, body) VALUES ".to_string();

        let (params, indexes) = parse_params(releases);

        for idxs in indexes {
            query = query.to_string() + &idxs;
        }

        let statement = guard.prepare(&query).await?;

        let params: Vec<&(dyn ToSql + Sync)> =
            params.iter().map(|e| e as &(dyn ToSql + Sync)).collect();

        guard.query(&statement, &params).await
    }
}

#[tonic::async_trait]
impl DbWriter for WriterService {
    async fn write(
        &mut self,
        request: tonic::Request<Release>,
    ) -> Result<tonic::Response<Receit>, Status> {
        let releases = request.into_inner();
        self.db_write(vec![releases]);
        todo!()
    }
}

pub fn parse_params(releases: Vec<Release>) -> (Vec<String>, Vec<String>) {
    let mut params = Vec::with_capacity(releases.len());
    let mut indexes = Vec::with_capacity(releases.len());
    let mut last_idx = 1;

    for release in releases {
        let parsed = format!("({}, {}, {})", release.version, release.date, release.notes);
        params.push(parsed);
        indexes.push(format!(
            "(${}, ${}, ${})",
            last_idx,
            last_idx + 1,
            last_idx + 2
        ));

        last_idx += 3;
    }

    (params, indexes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_mapping() {
        let releases_1 = Release {
            version: "v1.0.0".to_string(),
            date: "12-01-2022".to_string(),
            notes: "Test1".to_string(),
        };

        let releases_2 = Release {
            version: "v2.0.0".to_string(),
            date: "13-01-2022".to_string(),
            notes: "Test2".to_string(),
        };

        let releases = vec![releases_1, releases_2];
        let (params, indexes) = parse_params(releases);

        println!("Params: {:?}", params);
        println!("Indexes: {:?}", indexes);

        panic!()
    }
}
