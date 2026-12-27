# ytctl

YouTube sulla TV via Lounge API (libreria `pyytlounge`).
Resta Python: non esiste una libreria Rust equivalente.

```bash
~/homeauto-tv/venv/bin/python yt.py pair <codice>   # solo al primo accoppiamento
~/homeauto-tv/venv/bin/python yt.py play <video_id>
~/homeauto-tv/venv/bin/python yt.py pause|resume|next|status
```

L'auth Lounge (`yt_auth.json`, percorso da `YT_AUTH_FILE`) è un file locale
con permessi 600, escluso dal repo.
