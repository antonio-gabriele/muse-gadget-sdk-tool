//! camctl - tool telecamera Imou cucina (Rust, homeauto).
//! Comandi: snapshot [out] [width] | pan <left|right> <secondi> |
//!          tilt <up|down> <secondi> | status
//! Pan/tilt via ONVIF SOAP ContinuousMove su /onvif/ptz_service con
//! WS-Security UsernameToken digest, ProfileToken Profile000,
//! velocita' 0.3 (0.8 NON muove la camera, verificato 2026-12-27;
//! la CGI Dahua HTTP si blocca in timeout, non usarla).
use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

// IP camera da adattare: env CAMERA_IP (o ~/.homeauto-tools.env)
fn camera_ip() -> String { cfg("CAMERA_IP", "192.168.1.102") }
const SPEED: f64 = 0.3;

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

fn safety_code() -> String {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/home/toor".into());
    let path = cfg("CAMERA_SAFETY_CODE_FILE", &format!("{}/.config/homeauto-tools/safety-code.txt", home));
    std::fs::read_to_string(path)
        .expect("safety-code.txt non leggibile").trim().to_string()
}

fn snapshot(out: &str, width: u32) {
    let code = safety_code();
    let url = format!("rtsp://admin:{}@{}:554/cam/realmonitor?channel=1&subtype=0", code, camera_ip());
    let st = Command::new("ffmpeg")
        .args(["-y", "-v", "error", "-rtsp_transport", "tcp", "-i", &url,
               "-frames:v", "1", "-update", "1", "-vf",
               &format!("scale={}:-1", width), "-q:v", "5", out])
        .status().expect("ffmpeg non avviabile");
    if !st.success() { eprintln!("ffmpeg fallito: {}", st); std::process::exit(1); }
    let size = std::fs::metadata(out).map(|m| m.len()).unwrap_or(0);
    println!("{} {}", out, size);
}

// SHA1 (std-only, FIPS 180-1)
fn sha1(input: &[u8]) -> [u8; 20] {
    let mut h: [u32; 5] = [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0];
    let mut msg = input.to_vec();
    let bitlen = (input.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 { msg.push(0); }
    msg.extend_from_slice(&bitlen.to_be_bytes());
    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[4*i], chunk[4*i+1], chunk[4*i+2], chunk[4*i+3]]);
        }
        for i in 16..80 { w[i] = (w[i-3] ^ w[i-8] ^ w[i-14] ^ w[i-16]).rotate_left(1); }
        let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
        for i in 0..80 {
            let (f, k) = match i {
                0..=19 => ((b & c) | (!b & d), 0x5A827999u32),
                20..=39 => (b ^ c ^ d, 0x6ED9EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1BBCDC),
                _ => (b ^ c ^ d, 0xCA62C1D6),
            };
            let tmp = a.rotate_left(5).wrapping_add(f).wrapping_add(e)
                .wrapping_add(k).wrapping_add(w[i]);
            e = d; d = c; c = b.rotate_left(30); b = a; a = tmp;
        }
        h[0] = h[0].wrapping_add(a); h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c); h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
    }
    let mut out = [0u8; 20];
    for (i, v) in h.iter().enumerate() { out[4*i..4*i+4].copy_from_slice(&v.to_be_bytes()); }
    out
}

// Base64 (std-only)
fn b64(data: &[u8]) -> String {
    const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in data.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        out.push(T[(b[0] >> 2) as usize] as char);
        out.push(T[(((b[0] & 3) << 4) | (b[1] >> 4)) as usize] as char);
        out.push(if chunk.len() > 1 { T[(((b[1] & 15) << 2) | (b[2] >> 6)) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { T[(b[2] & 63) as usize] as char } else { '=' });
    }
    out
}

// timestamp UTC ISO8601 da epoch (algoritmo civile di Hinnant)
fn utc_now_iso8601() -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as i64;
    let days = secs.div_euclid(86400);
    let tod = secs.rem_euclid(86400);
    let (hh, mm, ss) = (tod / 3600, (tod % 3600) / 60, tod % 60);
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe/1460 + doe/36524 - doe/146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365*yoe + yoe/4 - yoe/100);
    let mp = (5*doy + 2) / 153;
    let d = doy - (153*mp + 2)/5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, hh, mm, ss)
}

fn nonce_bytes() -> [u8; 16] {
    let n = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let mut x = (n as u64) ^ ((n >> 64) as u64) ^ ((std::process::id() as u64) << 32);
    let mut out = [0u8; 16];
    for b in out.iter_mut() {
        x ^= x >> 12; x ^= x << 25; x ^= x >> 27;
        *b = (x.wrapping_mul(0x2545F4914F6CDD1D) >> 56) as u8;
    }
    out
}

fn soap_call(body_inner: &str) -> Result<String, String> {
    let code = safety_code();
    let nonce = nonce_bytes();
    let created = utc_now_iso8601();
    let mut digest_input = nonce.to_vec();
    digest_input.extend_from_slice(created.as_bytes());
    digest_input.extend_from_slice(code.as_bytes());
    let digest = b64(&sha1(&digest_input));
    let envelope = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<s:Envelope xmlns:s=\"http://www.w3.org/2003/05/soap-envelope\" xmlns:tptz=\"http://www.onvif.org/ver20/ptz/wsdl\" xmlns:tt=\"http://www.onvif.org/ver10/schema\">\n<s:Header><Security xmlns=\"http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-wssecurity-secext-1.0.xsd\" s:mustUnderstand=\"1\"><UsernameToken><Username>admin</Username><Password Type=\"http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-username-token-profile-1.0#PasswordDigest\">{}</Password><Nonce EncodingType=\"http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-soap-message-security-1.0#Base64Binary\">{}</Nonce><Created xmlns=\"http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-wssecurity-utility-1.0.xsd\">{}</Created></UsernameToken></Security></s:Header>\n<s:Body>{}</s:Body></s:Envelope>",
        digest, b64(&nonce), created, body_inner);
    let ip = camera_ip();
    let mut s = TcpStream::connect((ip.as_str(), 80)).map_err(|e| e.to_string())?;
    s.set_read_timeout(Some(Duration::from_secs(10))).ok();
    let req = format!("POST /onvif/ptz_service HTTP/1.1\r\nHost: {}\r\nContent-Type: application/soap+xml; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", ip, envelope.len(), envelope);
    s.write_all(req.as_bytes()).map_err(|e| e.to_string())?;
    let mut resp = String::new();
    s.read_to_string(&mut resp).map_err(|e| e.to_string())?;
    Ok(resp)
}

fn ptz(x: f64, y: f64, secs: f64, label: &str) {
    let move_body = format!("<tptz:ContinuousMove><tptz:ProfileToken>Profile000</tptz:ProfileToken><tptz:Velocity><tt:PanTilt x=\"{}\" y=\"{}\"/></tptz:Velocity></tptz:ContinuousMove>", x, y);
    match soap_call(&move_body) {
        Ok(r) if r.contains("ContinuousMoveResponse") => {}
        Ok(r) => { eprintln!("ContinuousMove rifiutato: {}", r.lines().next().unwrap_or("")); std::process::exit(1); }
        Err(e) => { eprintln!("ContinuousMove errore: {}", e); std::process::exit(1); }
    }
    std::thread::sleep(Duration::from_secs_f64(secs));
    let stop_body = "<tptz:Stop><tptz:ProfileToken>Profile000</tptz:ProfileToken><tptz:PanTilt>true</tptz:PanTilt></tptz:Stop>";
    match soap_call(stop_body) {
        Ok(r) if r.contains("StopResponse") => {}
        Ok(r) => { eprintln!("Stop rifiutato: {}", r.lines().next().unwrap_or("")); std::process::exit(1); }
        Err(e) => { eprintln!("Stop errore: {}", e); std::process::exit(1); }
    }
    println!("moved {} {}", label, secs);
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("status");
    match cmd {
        "snapshot" => {
            let out = args.get(2).map(|s| s.as_str()).unwrap_or("/tmp/cam.jpg");
            let width: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(800);
            snapshot(out, width);
        }
        "pan" | "tilt" => {
            let dir = args.get(2).map(|s| s.as_str()).unwrap_or("");
            let secs: f64 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(1.0);
            let (x, y) = match (cmd, dir) {
                ("pan", "left") => (-SPEED, 0.0),
                ("pan", "right") => (SPEED, 0.0),
                ("tilt", "up") => (0.0, SPEED),
                ("tilt", "down") => (0.0, -SPEED),
                _ => { eprintln!("uso: camctl pan <left|right> <secondi> | tilt <up|down> <secondi>"); std::process::exit(2); }
            };
            ptz(x, y, secs, dir);
        }
        "status" => println!("cam {} tool ok", camera_ip()),
        _ => println!("camctl - snapshot [out] [width] | pan <left|right> <secondi> | tilt <up|down> <secondi> | status"),
    }
}
