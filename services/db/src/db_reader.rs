use std::{pin::pin, sync::Arc};

use protos::dbreader::Release;
use tokio_postgres::{Client, types::Type};
use tokio_stream::StreamExt;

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

        let mut it = pin!(
            guard
                .query_typed_raw::<String, Vec<(String, Type)>>(&joined, vec![])
                .await
                .map_err(|e| e.as_db_error().cloned().unwrap().to_string())?
        );

        let mut res = vec![];
        while let Some(row) = it
            .try_next()
            .await
            .map_err(|e| e.as_db_error().cloned().unwrap().to_string())?
        {
            res.push(Release {
                version: row.get("version"),
                date: row.get("date"),
                notes: row.get("body"),
            });
        }

        Ok(res)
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

    if versions.len() == 1 {
        let version = versions.first().unwrap();
        return Ok(format!(
            "SELECT * FROM Releases WHERE version = '{version}'"
        ));
    }

    let query_base = "SELECT * FROM Releases WHERE ";
    let mut versions = versions
        .iter()
        .map(|version| format!("version = '{version}'"))
        .collect::<Vec<String>>()
        .join(" OR ");
    versions.push(';');

    Ok(query_base.to_string() + &versions)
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
    fn build_batch_query_uses_single_select_for_one_version() {
        let query = build_batch_query("v1.0.0").unwrap();

        assert_eq!(query, "SELECT * FROM Releases WHERE version = 'v1.0.0'");
    }

    #[test]
    fn build_batch_query_joins_multiple_versions_with_or() {
        let query = build_batch_query("v1.0.0;v2.0.0").unwrap();

        assert_eq!(
            query,
            "SELECT * FROM Releases WHERE version = 'v1.0.0' OR version = 'v2.0.0';"
        );
    }
}
