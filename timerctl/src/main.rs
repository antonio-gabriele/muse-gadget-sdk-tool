//! timerctl - timer su homeauto (Rust).
//! Comandi: set <secondi> <etichetta> | list | cancel <etichetta>
//! Alla scadenza suona 3 toni sul Panasonic (paplay, sink Bluetooth).
use std::process::{Command, Stdio};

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

fn timers_dir() -> String {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/home/toor".into());
    format!("{}/homeauto-tools/timers", home)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let dir = timers_dir();
    std::fs::create_dir_all(&dir).ok();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("");
    match cmd {
        "set" => {
            let secs: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or_else(|| {
                eprintln!("uso: timerctl set <secondi> <etichetta>");
                std::process::exit(2);
            });
            let label = args.get(3).cloned().unwrap_or_else(|| {
                eprintln!("uso: timerctl set <secondi> <etichetta>");
                std::process::exit(2);
            });
            let home = std::env::var("HOME").unwrap_or_else(|_| "/home/toor".into());
            // Sink Bluetooth e file tono da adattare: env PANASONIC_SINK / TIMER_TONE_WAV
            let sink = cfg("PANASONIC_SINK", "bluez_output.XX_XX_XX_XX_XX_XX.1");
            let tone = cfg("TIMER_TONE_WAV", &format!("{}/homeauto-tools/tone.wav", home));
            let xdg = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/run/user/1000".into());
            let script = format!(
                "sleep {}; export XDG_RUNTIME_DIR={}; for i in 1 2 3; do paplay --device={} {} 2>/dev/null; sleep 1; done; echo done > {}/{}.done",
                secs, xdg, sink, tone, dir, label
            );
            let child = Command::new("setsid")
                .args(["bash", "-c", &script])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .expect("setsid non avviabile");
            let pid = child.id();
            std::fs::write(format!("{}/{}.pid", dir, label), pid.to_string())
                .expect("pid file non scrivibile");
            println!("timer {} {} s pid {}", label, secs, pid);
        }
        "list" => {
            if let Ok(entries) = std::fs::read_dir(&dir) {
                let mut rows: Vec<String> = Vec::new();
                for e in entries.flatten() {
                    let name = e.file_name().to_string_lossy().to_string();
                    if let Some(label) = name.strip_suffix(".pid") {
                        let pid = std::fs::read_to_string(e.path()).unwrap_or_default().trim().to_string();
                        rows.push(format!("{} {}", label, pid));
                    }
                }
                rows.sort();
                for r in rows { println!("{}", r); }
            }
        }
        "cancel" => {
            let label = args.get(2).cloned().unwrap_or_else(|| {
                eprintln!("uso: timerctl cancel <etichetta>");
                std::process::exit(2);
            });
            let pid_file = format!("{}/{}.pid", dir, label);
            let pid = std::fs::read_to_string(&pid_file)
                .unwrap_or_else(|_| { eprintln!("timer non trovato: {}", label); std::process::exit(1); })
                .trim().to_string();
            let _ = Command::new("kill").args(["-9", &format!("-{}", pid)]).status();
            std::fs::remove_file(&pid_file).ok();
            println!("cancelled {}", label);
        }
        _ => println!("timerctl - set <secondi> <etichetta> | list | cancel <etichetta>"),
    }
}
