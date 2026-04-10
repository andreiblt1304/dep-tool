use std::{
    collections::HashMap,
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    sync::Arc,
};

use api::error::{AppError, AppResult};
use tokio::sync::Mutex;

use crate::crates_io::{CratesIOResponse, CratesState};
pub mod crates_io;

const CRATES_URL: &str = "https://crates.io/api/v1/crates";

#[tokio::main]
async fn main() -> AppResult<()> {
    let req_client = reqwest::Client::new();
    let listener = TcpListener::bind("127.0.0.1:7878")
        .map_err(|_| AppError::new("Error at binding TCP listener"))?;
    println!("Server bind to 127.0.0.1:7878");

    let arc = Arc::new(Mutex::new(req_client));

    while let Some(stream) = listener.incoming().next() {
        let stream =
            stream.map_err(|e| AppError::new(format!("Error at stream parsing, {}", e)))?;

        let new_arc = arc.clone();
        tokio::spawn(async move { handle_connection(new_arc, stream).await });
    }

    Ok(())
}

async fn handle_connection(client: Arc<Mutex<reqwest::Client>>, mut stream: TcpStream) {
    let buf_reader = BufReader::new(&stream);
    let request_line = buf_reader.lines().next().unwrap().unwrap();
    let client_lock = client.lock().await;

    println!("{:?}", request_line);

    let mut split = request_line.split("=").collect::<Vec<&str>>();

    if split.is_empty() {
        panic!("Error, invalid req format");
    }
    let mut crates_state = CratesState::default();
    let mut client_res = String::new();

    match split.remove(0) {
        "0" => {
            let mut kv_split = split.first().unwrap().split(";").collect::<Vec<&str>>();
            kv_split.retain(|kv| !kv.is_empty());

            for kv in kv_split {
                let comma_split = kv.split(",").collect::<Vec<&str>>();
                if comma_split.len() > 2 {
                    panic!("Invalid crate -> version format");
                }

                let (cr, version) = (*comma_split.first().unwrap(), *comma_split.last().unwrap());
                let crate_url = CRATES_URL.to_string() + "/" + cr;

                let res = client_lock
                    .get(crate_url)
                    .header("User-Agent", "dep-tool")
                    .send()
                    .await
                    .unwrap();

                let res = res.json::<CratesIOResponse>().await.unwrap();
                crates_state.insert_res(res).unwrap();
                let latest = crates_state.get_latest_versions(cr, version).unwrap();

                client_res.push_str(&(cr.to_string() + "="));

                for v in latest {
                    client_res.push_str(&(v.num + ";"));
                }
            }
        }
        "1" => {}
        _ => {}
    }

    println!("{}", client_res);

    stream.write_all(client_res.as_bytes()).unwrap();
}
