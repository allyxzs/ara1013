use ara1013::{de_json, demo_json, grafico_svg, Riscos, PORTA, VERSAO};
use ara1013::pagina::PAGINA;
use std::io::{Read, Write};
use std::net::TcpListener;
fn responder(stream: &mut std::net::TcpStream, code: u16, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {} OK\r\nContent-Type: {}; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", code, ctype, body.len(), body);
}
fn serve() {
    let listener = TcpListener::bind(("127.0.0.1", PORTA)).expect("bind 127.0.0.1");
    println!("ara1013 http://127.0.0.1:{}", PORTA);
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            let mut buf = [0u8; 8192];
            let n = s.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]).to_string();
            let mut parts = req.split_whitespace();
            let method = parts.next().unwrap_or(""); let path = parts.next().unwrap_or("/");
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match (method, path) {
                ("GET", "/") => responder(&mut s, 200, "text/html", PAGINA),
                ("GET", "/api/health") => responder(&mut s, 200, "application/json", &format!("{{\"ok\":true,\"agente\":\"ara1013\",\"porta\":{}}}", PORTA)),
                ("GET", "/api/demo") => responder(&mut s, 200, "application/json", &demo_json()),
                ("POST", "/api/risco") => responder(&mut s, 200, "application/json", &de_json(body).json()),
                _ => responder(&mut s, 404, "application/json", "{\"erro\":\"not found\"}"),
            }
        }
    }
}
fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let mut args: Vec<String> = Vec::new(); let mut i = 0;
    while i < raw.len() { if raw[i] == "--lang" { i += 2; continue; } args.push(raw[i].clone()); i += 1; }
    match args.first().map(|s| s.as_str()).unwrap_or("demo") {
        "--version" => println!("ara1013 {}", VERSAO),
        "demo" => println!("{}", demo_json()),
        "risco" => {
            let txt = args.get(1).map(|p| std::fs::read_to_string(p).unwrap_or_default()).unwrap_or_default();
            println!("{}", if txt.is_empty() { Riscos::demo().json() } else { de_json(&txt).json() });
        }
        "grafico" => {
            let svg = grafico_svg();
            if let Some(p) = args.get(1) { std::fs::write(p, svg).expect("write grafico"); } else { print!("{}", svg); }
        }
        "serve" => serve(),
        _ => { eprintln!("usage: ara1013 demo|risco <file>|grafico [file]|serve|--version"); std::process::exit(2); }
    }
}
