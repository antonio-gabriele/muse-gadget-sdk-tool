#!/usr/bin/env python3
import sys,time,json
from vidaa import VidaaTV
import os
def _cfg(key, default):
    if os.environ.get(key):
        return os.environ[key]
    try:
        with open(os.path.expanduser("~/.homeauto-tools.env")) as f:
            for line in f:
                line = line.strip()
                if "=" in line and not line.startswith("#"):
                    k, v = line.split("=", 1)
                    if k.strip() == key:
                        return v.strip().strip('"')
    except OSError:
        pass
    return default

# IP/MAC TV da adattare: env TV_IP / TV_MAC (o ~/.homeauto-tools.env)
tv=VidaaTV(_cfg('TV_IP','192.168.1.103'),mac_address=_cfg('TV_MAC','aa:bb:cc:dd:ee:ff'),use_dynamic_auth=True,brand='his')
cmd=sys.argv[1] if len(sys.argv)>1 else 'status'
arg=sys.argv[2] if len(sys.argv)>2 else None
if not tv.connect(): print(json.dumps({'ok':False,'error':'connect'})); raise SystemExit(1)
time.sleep(1.5)
try:
    if cmd=='status': out={'ok':True,'on':tv.is_on(),'volume':tv.get_volume(),'state':tv.get_state()}
    elif cmd=='off': tv.power_off(); out={'ok':True,'action':'off'}
    elif cmd=='on': tv.power_on(); out={'ok':True,'action':'on'}
    elif cmd=='power': tv.power(); out={'ok':True,'action':'power'}
    elif cmd=='volume': tv.set_volume(int(arg)); out={'ok':True,'volume':int(arg)}
    elif cmd=='volup': tv.volume_up(); out={'ok':True,'action':'volup'}
    elif cmd=='voldown': tv.volume_down(); out={'ok':True,'action':'voldown'}
    elif cmd=='mute': tv.mute(); out={'ok':True,'action':'mute'}
    elif cmd=='source': tv.set_source(arg); out={'ok':True,'source':arg}
    elif cmd=='app': tv.launch_app(arg); out={'ok':True,'app':arg}
    elif cmd=='key': tv.send_key(arg); out={'ok':True,'key':arg}
    elif cmd in ('home','menu','back','up','down','left','right','ok'): getattr(tv,cmd)(); out={'ok':True,'action':cmd}
    else: out={'ok':False,'error':'unknown command'}
    time.sleep(0.7); print(json.dumps(out))
finally: tv.disconnect()
