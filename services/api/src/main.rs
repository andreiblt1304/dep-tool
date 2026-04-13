use std::{
    collections::HashMap,
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    str::FromStr,
    sync::Arc,
};

use api::error::{AppError, AppResult};
use tokio::sync::Mutex;
use tool::Tool;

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
        tokio::spawn(async move {
            if let Err(e) = handle_connection(new_arc, stream).await {
                println!("{}", e);
            }
        });
    }

    Ok(())
}

pub struct ToolRequest {
    inner: String,
}
impl ToolRequest {
    fn from_reader(reader: BufReader<&TcpStream>) -> AppResult<Self> {
        let Some(lines) = reader.lines().next() else {
            return Err(AppError::new("Empty request"));
        };
        match lines {
            Ok(v) => Ok(Self { inner: v }),
            Err(e) => Err(AppError::new(format!(
                "Error at getting lines from reader: {}",
                e
            ))),
        }
    }
}

// [0 = clap: 1.0.0; tokio: 1.0.0]
// 0 -> [(clap, 1.0.0), (tokio, 1.0.0)]

#[derive(Debug)]
pub struct Dependency {
    name: String,
    version: String,
}
impl Dependency {
    fn from_str(raw: &str) -> AppResult<Self> {
        let split = raw.split(":").collect::<Vec<&str>>();

        match split.len() {
            2 => {
                let (name, version) = (split.first().unwrap(), split.last().unwrap());
                if name.is_empty() || version.is_empty() {
                    return Err(AppError::new("Invalid dependency format"));
                }

                Ok(Self {
                    name: name.to_string(),
                    version: version.to_string(),
                })
            }
            _ => Err(AppError::new("Invalid dependency format")),
        }
    }
}

pub struct ToolReqLine {
    tool: Tool,
    deps: Vec<Dependency>,
}
impl ToolReqLine {
    fn from_str(raw: &str) -> AppResult<Self> {
        let mut split = raw.split("=").collect::<Vec<&str>>();
        split.retain(|s| !s.is_empty());
        println!("{:?}", split);

        match split.len() {
            2 => {
                let Ok(tool) = Tool::from_str(split.first().unwrap()) else {
                    return Err(AppError::new("Invalid tool type"));
                };
                let deps_raw = split.last().cloned().unwrap();

                let mut deps = vec![];
                for raw in deps_raw.split(";") {
                    if raw.is_empty() {
                        continue;
                    }

                    deps.push(Dependency::from_str(raw)?);
                }

                Ok(Self { tool, deps })
            }
            _ => Err(AppError::new("Invalid key value request line")),
        }
    }
}

#[derive(Debug)]
pub struct ToolReqMap {
    map: HashMap<Tool, Vec<Dependency>>,
}
impl ToolReqMap {
    fn split_to_kv(req: ToolRequest) -> AppResult<Self> {
        let by_pipe = req.inner.split("|");
        let mut map = HashMap::new();

        for req_line in by_pipe {
            let Ok(line) = ToolReqLine::from_str(req_line) else {
                continue;
            };
            map.insert(line.tool, line.deps);
        }

        Ok(Self { map })
    }
}

async fn handle_connection(
    client: Arc<Mutex<reqwest::Client>>,
    mut stream: TcpStream,
) -> AppResult<()> {
    let buf_reader = BufReader::new(&stream);
    let request_line = ToolRequest::from_reader(buf_reader)?;
    let client_lock = client.lock().await;
    let tool_request_map = ToolReqMap::split_to_kv(request_line)?;

    //for (k, v) in tool_request_map {
    //    let url =
    //    //let crates_res = self.g
    //}

    println!("{:?}", tool_request_map);

    //stream
    //    .write_all(client_res.as_bytes())
    //    .map_err(|e| AppError::new(format!("Error at writing stream: {}", e)))
    //
    Ok(())
}
