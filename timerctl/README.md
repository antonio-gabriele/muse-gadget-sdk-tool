# timerctl

Timer su homeauto con avviso sonoro. Binario Rust, solo std.

```bash
timerctl set <secondi> <etichetta>
timerctl list
timerctl cancel <etichetta>
```

Alla scadenza suona 3 toni via `paplay` sul sink Bluetooth configurato
(`PANASONIC_SINK`, file tono `TIMER_TONE_WAV`) e scrive
`~/homeauto-tools/timers/<etichetta>.done`.

Build: `cargo build --release`
