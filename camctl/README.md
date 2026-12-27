# camctl

Telecamera Imou (Ranger 2C) in locale. Binario Rust, solo std.

```bash
camctl snapshot [file] [larghezza]   # frame RTSP via ffmpeg
camctl pan left|right <secondi>
camctl tilt up|down <secondi>
camctl status
```

Config: `CAMERA_IP`, `CAMERA_SAFETY_CODE_FILE` (env o
`~/.homeauto-tools.env`). Il safety code (etichetta sotto la camera) sta in
un file locale con permessi 600, mai nel repo.

## Come si muove (verificato sul campo, 2026-12-27)

- Movimento: ONVIF SOAP `ContinuousMove` su
  `http://<CAMERA_IP>/onvif/ptz_service`, WS-Security UsernameToken digest
  (utente `admin` + safety code), ProfileToken `Profile000`, poi `Stop`
  con PanTilt=true.
- **Velocità 0.3**: con velocità 0.8 la camera accetta il comando ma non si
  muove di un millimetro. Con 0.3 si muove correttamente.
- La CGI Dahua HTTP (`/cgi-bin/ptz.cgi`) si blocca in timeout: non usarla.
- `RelativeMove`/`AbsoluteMove`/preset non sono supportati da questo modello.
- La posizione ONVIF restituita da `GetStatus` è inaffidabile (valore fisso
  anche dopo movimenti manuali): calibrare dalle foto, non dai numeri.
- Range dichiarato: pan 0–355°, tilt −5–80°.

Build: `cargo build --release` (richiede `ffmpeg` per gli snapshot).
