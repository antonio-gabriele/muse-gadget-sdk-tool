#!/usr/bin/env python3
import asyncio,sys,json,os
from pyytlounge import YtLoungeApi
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

# Auth YouTube Lounge: file locale NON versionato (env YT_AUTH_FILE)
AUTH=_cfg('YT_AUTH_FILE', os.path.expanduser('~/.config/homeauto-tools/yt_auth.json'))
async def main():
    api=YtLoungeApi('homeauto-Muse')
    await api.__aenter__()
    cmd=sys.argv[1]; arg=sys.argv[2] if len(sys.argv)>2 else None
    if cmd=='pair':
        ok=await api.pair(arg)
        print('pair',ok,'paired',api.paired())
        if ok:
            state=api.auth.serialize() if hasattr(api,'auth') else None
            print('auth_state_type',type(state))
            if state: json.dump(state,open(AUTH,'w'))
            print('screen',api.screen_name)
        return
    if os.path.exists(AUTH):
        data=json.load(open(AUTH))
        try: api.auth.deserialize(data)
        except Exception as e: print('deserialize_err',e)
    print('paired',api.paired())
    ok=await api.connect()
    print('connect',ok,'connected',api.connected())
    if cmd=='play': print('play',await api.play_video(arg))
    elif cmd=='pause': print(await api.pause())
    elif cmd=='resume': print(await api.play())
    elif cmd=='next': print(await api.next())
    elif cmd=='status': print('now',api.get_now_playing())
    await asyncio.sleep(1)
    await api.disconnect()
asyncio.run(main())
