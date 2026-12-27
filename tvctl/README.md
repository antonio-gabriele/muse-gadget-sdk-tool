# tvctl

TV Hisense via protocollo VIDAA in locale (libreria `vidaa-control`).
Resta Python: non esiste una libreria Rust equivalente.

```bash
~/homeauto-tv/venv/bin/python tvctl.py status|on|off|power
~/homeauto-tv/venv/bin/python tvctl.py volume <n>|volup|voldown|mute
~/homeauto-tv/venv/bin/python tvctl.py source <arg>|app <arg>|key <arg>
~/homeauto-tv/venv/bin/python tvctl.py home|menu|back|up|down|left|right|ok
```

Config: `TV_IP`, `TV_MAC` (env o `~/.homeauto-tools.env`). Il token di
pairing VIDAA (`tokens.json`) è un file locale, escluso dal repo.
Nota: in deep standby la TV non risponde in rete e va accesa col telecomando.
Canali a due cifre: inviare le cifre con `key KEY_<n>` dalla schermata home.
