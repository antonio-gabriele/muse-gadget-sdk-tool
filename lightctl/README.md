# lightctl

Luci Shelly in locale via HTTP (niente cloud). Binario Rust, solo std.

```bash
lightctl cucina on|off|status
lightctl camera on|off|status
```

Dopo ogni comando rilegge lo stato e stampa `ison= True|False` verificato.
IP da `LIGHT_CUCINA_IP` / `LIGHT_CAMERA_IP` (env o `~/.homeauto-tools.env`).

Build: `cargo build --release`
