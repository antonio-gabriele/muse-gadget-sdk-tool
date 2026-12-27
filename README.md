# homeauto-tools

Tool di casa di Antonio, eseguiti in locale su **homeauto** (Raspberry Pi 4,
bridge domotico senza Home Assistant e senza VPS). Ogni tool ha la sua
cartella. Regola di lavoro: quando un comando è verificato, diventa un tool
stabile qui dentro e si usa direttamente, niente script usa-e-getta.

## Tool

| Tool | Linguaggio | Cosa fa |
|---|---|---|
| [`lightctl/`](lightctl/) | Rust (solo std) | Luci Shelly locali on/off/status via HTTP |
| [`camctl/`](camctl/) | Rust (solo std) | Telecamera Imou: snapshot RTSP, pan/tilt ONVIF |
| [`timerctl/`](timerctl/) | Rust (solo std) | Timer con 3 toni su speaker Bluetooth (Panasonic) |
| [`tvctl/`](tvctl/) | Python | TV Hisense (VIDAA): power, volume, sorgenti, app, tasti |
| [`ytctl/`](ytctl/) | Python | YouTube sulla TV via Lounge API: play/pause/next |

`tvctl`/`ytctl` restano Python perché non esistono librerie Rust equivalenti
per VIDAA e YouTube Lounge.

## Architettura

```
Muse (agente) ──► homeauto (Raspberry Pi, LAN)
                     ├─ lightctl  ──HTTP──► Shelly cucina / camera
                     ├─ camctl    ──RTSP/ONVIF──► telecamera Imou
                     ├─ timerctl  ──paplay/Bluetooth──► Panasonic SC-DM504
                     ├─ tvctl     ──VIDAA──► TV Hisense
                     └─ ytctl     ──Lounge API──► app YouTube sulla TV
```

Tutto il controllo è locale sulla LAN di casa; nessun cloud nel percorso
(tranne l'app YouTube stessa).

## Configurazione (niente segreti nel repo)

IP, MAC e percorsi locali **non** sono nel codice: ogni tool li legge da
variabili d'ambiente oppure dal file locale `~/.homeauto-tools.env`
(righe `CHIAVE=valore`, mai versionato). Esempio:

```ini
LIGHT_CUCINA_IP=192.168.1.100
LIGHT_CAMERA_IP=192.168.1.101
CAMERA_IP=192.168.1.102
CAMERA_SAFETY_CODE_FILE=/home/pi/.config/homeauto-tools/safety-code.txt
TV_IP=192.168.1.103
TV_MAC=aa:bb:cc:dd:ee:ff
PANASONIC_SINK=bluez_output.XX_XX_XX_XX_XX_XX.1
TIMER_TONE_WAV=/home/pi/homeauto-tools/tone.wav
YT_AUTH_FILE=/home/pi/.config/homeauto-tools/yt_auth.json
```

I default nel codice sono placeholder da adattare.

## Compilare e installare (Rust)

```bash
for t in lightctl camctl timerctl; do
  (cd $t && cargo build --release)
  cp $t/target/release/$t ~/homeauto-tools/
done
```

Nessuna dipendenza da crates.io: solo libreria standard (SHA1 e Base64 per
la WS-Security ONVIF sono implementate in `camctl/src/main.rs`).

## Python (tvctl / ytctl)

```bash
python3 -m venv ~/homeauto-tv/venv
~/homeauto-tv/venv/bin/pip install -r tvctl/requirements.txt -r ytctl/requirements.txt
~/homeauto-tv/venv/bin/python tvctl/tvctl.py status
~/homeauto-tv/venv/bin/python ytctl/yt.py play <video_id>
```

## Note di sicurezza

- Safety code della telecamera, token VIDAA (`tokens.json`) e auth YouTube
  Lounge (`yt_auth.json`) vivono solo in file locali con permessi 600,
  esclusi da `.gitignore`. Non committarli mai.
- `~/.homeauto-tools.env` contiene gli indirizzi reali della LAN: anche lui
  è fuori dal repo.
- I tool parlano solo con dispositivi sulla LAN; non esporre homeauto su
  Internet senza autenticazione e isolamento dei tool.
