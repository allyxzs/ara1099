use ara1099::catalogo::{catalog_json, demo_json, roles, search, themes, CATALOG};
use ara1099::grafico::chart_svg;
use ara1099::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn demo(lang: &str) {
    let title = match lang {
        "pt" => "ARA 1099 — Central Suprema Mundo Físico (demo, 2026-12-17)",
        "es" => "ARA 1099 — Central Suprema Mundo Físico (demo, 2026-12-17)",
        _ => "ARA 1099 — Physical World Supreme Central (demo, 2026-12-17)",
    };
    println!("{}", title);
    println!(
        "{} agents · {} themes · {} roles (incl. hub) · gap ara1001 (older repo, outside the map)",
        CATALOG.len(),
        themes().len(),
        roles().len()
    );
    for (k, label, c) in roles() {
        println!("- {:<12} {:<14} {}", k, label, c);
    }
    for a in CATALOG.iter().take(3).chain(CATALOG.iter().rev().take(2).collect::<Vec<_>>().into_iter().rev()) {
        println!("- {} {:<38} {}", a.repo(), a.name, a.url());
    }
}

fn catalog_cmd(args: &[String]) {
    let mut q = String::new();
    let (mut theme, mut role) = (String::new(), String::new());
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--theme" if i + 1 < args.len() => { theme = args[i + 1].clone(); i += 2; }
            "--role" if i + 1 < args.len() => { role = args[i + 1].clone(); i += 2; }
            "--lang" => { i += 2; }
            other => { if !q.is_empty() { q.push(' '); } q.push_str(other); i += 1; }
        }
    }
    let found = search(&q, &theme, &role);
    for a in &found {
        println!("{} {:<40} {:<22} {}", a.repo(), a.name, a.theme, a.url());
    }
    println!("{} of {} agents", found.len(), CATALOG.len());
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body);
}

fn url_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'+' => { out.push(b' '); i += 1; }
            b'%' if i + 2 < b.len() => {
                let hex = std::str::from_utf8(&b[i + 1..i + 3]).unwrap_or("");
                match u8::from_str_radix(hex, 16) {
                    Ok(v) => { out.push(v); i += 3; }
                    Err(_) => { out.push(b[i]); i += 1; }
                }
            }
            c => { out.push(c); i += 1; }
        }
    }
    String::from_utf8_lossy(&out).to_string()
}

fn query_param(query: &str, key: &str) -> String {
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            if k == key {
                return url_decode(v);
            }
        }
    }
    String::new()
}

/// Extract a simple "key":"value" string field from a JSON body.
fn json_field(body: &str, key: &str) -> String {
    let pat = format!("\"{}\"", key);
    if let Some(pos) = body.find(&pat) {
        let rest = &body[pos + pat.len()..];
        if let Some(start) = rest.find('"') {
            let rest = &rest[start + 1..];
            if let Some(end) = rest.find('"') {
                return rest[..end].to_string();
            }
        }
    }
    String::new()
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:10990").expect("bind 127.0.0.1:10990");
    println!("ARA 1099 Physical World Supreme Central at http://127.0.0.1:10990");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 { break; }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:")
                        .and_then(|v| v.trim().parse().ok()))
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
            if raw.len() > 1_000_000 { break; }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        let path = first.split_whitespace().nth(1).unwrap_or("/").to_string();
        let (route, query) = match path.split_once('?') {
            Some((r, q)) => (r.to_string(), q.to_string()),
            None => (path.clone(), String::new()),
        };
        if first.starts_with("GET ") && route == "/api/health" {
            respond(&mut stream, "200 OK", "application/json",
                "{\"ok\":true,\"agente\":\"ara1099\",\"porta\":10990}");
        } else if first.starts_with("GET ") && route == "/api/demo" {
            respond(&mut stream, "200 OK", "application/json", &demo_json());
        } else if first.starts_with("GET ") && route == "/api/catalog" {
            let body = catalog_json(&query_param(&query, "q"), &query_param(&query, "theme"), &query_param(&query, "role"));
            respond(&mut stream, "200 OK", "application/json", &body);
        } else if first.starts_with("POST ") && (route == "/api/catalog" || route == "/api/search") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            let out = catalog_json(&json_field(body, "q"), &json_field(body, "theme"), &json_field(body, "role"));
            respond(&mut stream, "200 OK", "application/json", &out);
        } else if first.starts_with("GET ") && (route == "/" || route == "/index.html") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.windows(2).find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str()).unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1099 1.0.0"),
        "demo" => demo(lang),
        "catalog" | "catalogo" => catalog_cmd(&args[1..]),
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg()).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | catalog [query] [--theme key] [--role key] | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
