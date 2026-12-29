// axum_hello — axum web framework on z/OS (rides the proven hyper stack).
//
// Serves:
//   GET /          -> "HELLO_FROM_AXUM_ZOS"
//   GET /json      -> {"message":"axum works on z/OS","status":"ok"}
//   POST /echo     -> echoes the request body
// then a raw std TCP client validates all three. Prints AXUM_SMOKE_DONE.

use axum::Json;
use axum::routing::{get, post};
use axum::Router;
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::TcpStream;

async fn root() -> &'static str {
    "HELLO_FROM_AXUM_ZOS"
}

async fn json_route() -> Json<Value> {
    Json(json!({
        "message": "axum works on z/OS",
        "status": "ok"
    }))
}

async fn echo(body: String) -> String {
    body
}

fn http_get(path: &str, body: Option<&str>) -> String {
    let b = body.unwrap_or("");
    format!(
        "{} {} HTTP/1.1\r\nHost: localhost\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        if body.is_some() { "POST" } else { "GET" },
        path,
        b.len(),
        b
    )
}

fn request(addr: &str, raw: &str) -> String {
    let mut c = TcpStream::connect(addr).expect("connect");
    c.write_all(raw.as_bytes()).expect("send");
    let mut buf = vec![0u8; 8192];
    let mut total = 0;
    loop {
        let n = c.read(&mut buf[total..]).unwrap_or(0);
        if n == 0 {
            break;
        }
        total += n;
    }
    String::from_utf8_lossy(&buf[..total]).to_string()
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(root))
        .route("/json", get(json_route))
        .route("/echo", post(echo));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:18081")
        .await
        .expect("bind");
    println!("axum server listening on 127.0.0.1:18081");

    let server = tokio::spawn(async move {
        axum::serve(listener, app).await.expect("axum serve");
    });

    tokio::time::sleep(std::time::Duration::from_millis(500)).await;

    let addr = "127.0.0.1:18081";
    let mut pass = 0;

    // 1: plain text route
    let r = request(addr, &http_get("/", None));
    println!("--- GET / ---\n{}", r);
    if r.starts_with("HTTP/1.1 200") && r.contains("HELLO_FROM_AXUM_ZOS") {
        pass += 1;
    }

    // 2: JSON route
    let r = request(addr, &http_get("/json", None));
    println!("--- GET /json ---\n{}", r);
    if r.starts_with("HTTP/1.1 200") && r.contains("\"axum works on z/OS\"") {
        pass += 1;
    }

    // 3: POST echo route
    let r = request(addr, &http_get("/echo", Some("ECHO_PAYLOAD_42")));
    println!("--- POST /echo ---\n{}", r);
    if r.starts_with("HTTP/1.1 200") && r.contains("ECHO_PAYLOAD_42") {
        pass += 1;
    }

    server.abort();
    println!("AXUM_SMOKE_DONE pass={}/3", pass);
    if pass < 3 {
        std::process::exit(1);
    }
}
