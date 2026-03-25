use std::sync::Arc;

use protos::dbwriter::Release;
use tokio::sync::Mutex;
use tokio_postgres::{Client, types::ToSql};

pub struct Writer {
    client: Arc<tokio::sync::Mutex<tokio_postgres::Client>>,
}

impl Writer {
    pub fn new(client: Arc<Mutex<Client>>) -> Self {
        Self { client }
    }

    pub async fn db_write(
        &mut self,
        releases: Vec<Release>,
    ) -> Result<Vec<tokio_postgres::Row>, String> {
        let guard = self.client.lock().await;
        let mut query = "INSERT INTO Releases (version, date, body) VALUES ".to_string();

        let (params, indexes) = parse_params(releases);

        for idxs in indexes {
            query = query.to_string() + &idxs;
        }

        let statement = guard.prepare(&query).await.map_err(|e| e.to_string())?;

        let params: Vec<&(dyn ToSql + Sync)> =
            params.iter().map(|e| e as &(dyn ToSql + Sync)).collect();

        guard
            .query(&statement, &params)
            .await
            .map_err(|e| e.to_string())
    }
}

pub fn parse_params(releases: Vec<Release>) -> (Vec<String>, Vec<String>) {
    let mut params = Vec::with_capacity(releases.len());
    let mut indexes = Vec::with_capacity(releases.len());
    let mut last_idx = 1;

    for release in releases {
        params.push(release.version);
        params.push(release.date);
        params.push(release.notes);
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

    #[test]
    fn test_mapping() {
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

        assert_eq!(
            params,
            vec![
                "v1.0.0".to_string(),
                "12-01-2022".to_string(),
                "Test1".to_string(),
                "v2.0.0".to_string(),
                "13-01-2022".to_string(),
                "Test2".to_string(),
            ]
        );
        assert_eq!(
            indexes,
            vec!["($1, $2, $3)".to_string(), "($4, $5, $6)".to_string(),]
        );
    }
}
