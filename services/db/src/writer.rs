use std::sync::Arc;

use tokio::sync::Mutex;
use tokio_postgres::{Client, types::ToSql};

use crate::writer_service::writer::Release;

pub struct Writer {}

impl Writer {
    pub fn new(client: Arc<Mutex<Client>>) -> Self {
        Self { client }
    }
}
