//! lightctl - tool luci Shelly locali (Rust). Comandi: <cucina|camera> <on|off|status>
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

// Configurazione: variabile d'ambiente, oppure ~/.homeauto-tools.env
// (file locale NON versionato, righe CHIAVE=valore), oppure default.
fn cfg(key: &str, default: &str) -> String {
    if let Ok(v) = std::env::var(key) { if !v.is_empty() { return v; } }
    let home = std::env::var("HOME").unwrap_or_default();
    if let Ok(text) = std::fs::read_to_string(format!("{}/.homeauto-tools.env", home)) {
        for line in text.lines() {
            let line = line.trim();
            if let Some((k, v)) = line.split_once('=') {
                if k.trim() == key { return v.trim().trim_matches('"').to_string(); }
            }
        }
    }
    default.to_string()
}

fn http_get(ip: &str, path: &str) -> Result<String, String> {
    let mut s = TcpStream::connect((ip, 80)).map_err(|e| e.to_string())?;
    s.set_read_timeout(Some(Duration::from_secs(5))).ok();
    let req = format!("GET {} HTTP/1.0\r\nHost: {}\r\nConnection: close\r\n\r\n", path, ip);
    s.write_all(req.as_bytes()).map_err(|e| e.to_string())?;
    let mut resp = String::new();
    s.read_to_string(&mut resp).map_err(|e| e.to_string())?;
    match resp.split("\r\n\r\n").nth(1) {
        Some(body) => Ok(body.trim().to_string()),
        None => Err(format!("risposta HTTP non valida: {}", resp)),
    }
}

fn ison(body: &str) -> Option<bool> {
    let idx = body.find("\"ison\"")?;
    let rest = body[idx + 6..].trim_start_matches(|c| c == ':' || c == ' ');
    if rest.starts_with("true") { Some(true) }
    else if rest.starts_with("false") { Some(false) }
    else { None }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("uso: lightctl <cucina|camera> <on|off|status>");
        std::process::exit(2);
    }
    let name = args[1].as_str();
    let action = args[2].as_str();
    // IP da adattare: env LIGHT_CUCINA_IP / LIGHT_CAMERA_IP (o ~/.homeauto-tools.env)
    let ip_owned = match name {
        "cucina" => cfg("LIGHT_CUCINA_IP", "192.168.1.100"),
        "camera" => cfg("LIGHT_CAMERA_IP", "192.168.1.101"),
        _ => { eprintln!("luce sconosciuta: {} (cucina|camera)", name); std::process::exit(2); }
    };
    let ip = ip_owned.as_str();
    if action == "on" || action == "off" {
        match http_get(ip, &format!("/relay/0?turn={}", action)) {
            Ok(body) => println!("{} {}", name, body),
            Err(e) => { eprintln!("errore: {}", e); std::process::exit(1); }
        }
    } else if action != "status" {
        eprintln!("azione sconosciuta: {} (on|off|status)", action);
        std::process::exit(2);
    }
    match http_get(ip, "/relay/0") {
        Ok(body) => match ison(&body) {
            Some(v) => println!("{} ison= {}", name, if v { "True" } else { "False" }),
            None => { eprintln!("ison non trovato in: {}", body); std::process::exit(1); }
        },
        Err(e) => { eprintln!("errore: {}", e); std::process::exit(1); }
    }
}
