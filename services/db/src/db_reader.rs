use std::sync::Arc;

use protos::dbreader::Release;
use tokio_postgres::Client;

pub struct Reader {
    client: Arc<tokio::sync::Mutex<tokio_postgres::Client>>,
}

impl Reader {
    pub fn new(client: Arc<tokio::sync::Mutex<Client>>) -> Self {
        Self { client }
    }

    pub async fn db_read(&mut self, query: String) -> Result<Vec<Release>, String> {
        let guard = self.client.lock().await;
        let joined = build_batch_query(&query)?;

        println!("{joined}");

        match guard.query(&joined, &[]).await {
            Ok(v) => Ok(v
                .iter()
                .map(|r| Release {
                    version: r.get("version"),
                    date: r.get("date"),
                    notes: r.get("body"),
                })
                .collect::<Vec<Release>>()),
            Err(e) => {
                println!("{:?}", e.as_db_error().unwrap());
                Err(e.to_string())
            }
        }
    }
}

fn parse_versions(query: &str) -> Result<Vec<String>, String> {
    let versions = query
        .split(';')
        .map(str::trim)
        .filter(|version| !version.is_empty())
        .map(str::to_string)
        .collect::<Vec<String>>();

    if versions.is_empty() {
        return Err("Empty query".to_string());
    }

    Ok(versions)
}

fn build_batch_query(query: &str) -> Result<String, String> {
    let versions = parse_versions(query)?;

    Ok(versions
        .iter()
        .map(|version| format!("SELECT * FROM Releases WHERE version = '{version}'"))
        .collect::<Vec<String>>()
        .join(";"))
}

#[cfg(test)]
mod tests {
    use super::{build_batch_query, parse_versions};

    #[test]
    fn parse_versions_rejects_empty_query() {
        assert_eq!(parse_versions(""), Err("Empty query".to_string()));
        assert_eq!(parse_versions(" ; ; "), Err("Empty query".to_string()));
    }

    #[test]
    fn parse_versions_trims_and_ignores_blank_segments() {
        let versions = parse_versions(" v1.0.0 ; ; v2.0.0 ; ").unwrap();

        assert_eq!(versions, vec!["v1.0.0", "v2.0.0"]);
    }

    #[test]
    fn build_batch_query_creates_one_select_per_version() {
        let query = build_batch_query("v1.0.0;v2.0.0").unwrap();

        assert_eq!(
            query,
            "SELECT * FROM Statement WHERE Version = v1.0.0;\
SELECT * FROM Statement WHERE Version = v2.0.0"
        );
    }
}
