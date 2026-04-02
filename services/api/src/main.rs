use std::{
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
};

use api::{
    error::{AppError, AppResult},
    threads::ThreadPool,
};

const REACT_BASE_URL: &str = "/repos/facebook/react";

#[tokio::main]
async fn main() -> AppResult<()> {
    let listener = TcpListener::bind("127.0.0.1:7878")
        .map_err(|_| AppError::new("Error at binding TCP listener"))?;
    println!("Server bind to 127.0.0.1:7878");
    let thread_pool = ThreadPool::new();

    while let Some(stream) = listener.incoming().next() {
        let stream =
            stream.map_err(|e| AppError::new(format!("Error at stream parsing, {}", e)))?;

        thread_pool.execute(|| handle_connection(stream));
    }

    Ok(())
}

fn handle_connection(mut stream: TcpStream) {
    let buf_reader = BufReader::new(&stream);
    let request_line = buf_reader.lines().next().unwrap().unwrap();

    let (status_line, filename) = match &request_line[..] {
        "GET / HTTP/1.1" => ("HTTP/1.1 200 OK", "hello.html"),
        "GET /sleep HTTP/1.1" => ("HTTP/1.1 200 OK", "hello.html"),
        _ => ("HTTP/1.1 404 NOT FOUND", "404.html"),
    };

    let length = filename.len();
    let response = format!("{status_line}\r\nContent-Length: {length}\r\n\r\n{filename}");
    stream.write_all(response.as_bytes()).unwrap();
}
