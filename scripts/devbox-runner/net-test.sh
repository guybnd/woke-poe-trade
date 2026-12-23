#!/bin/bash
# Checks from inside a running runner, as the jobs' user, that it reaches the
# internet and nothing at home. Takes the addresses to try: "address:port ...".
# Out of reach means refused at once by the container's own rules: a wait would
# be the machine's firewall, or nothing there.
exec python3 - "$@" <<'PY'
import glob, os, socket, subprocess, sys, time
wrong = 0
def say(ok, good, bad):
    global wrong
    print('ok   ' if ok else 'WRONG', good if ok else bad)
    wrong += not ok
def attempt(addr, bound):
    host, port = addr.rsplit(':', 1)
    s = socket.socket(); s.settimeout(4)
    # Tied to the network card, which gets around a missing route.
    if bound: s.setsockopt(socket.SOL_SOCKET, socket.SO_BINDTODEVICE, b'eth0')
    t = time.time()
    try: s.connect((host, int(port))); return 'answers'
    except ConnectionRefusedError: return 'refused' if time.time() - t < 0.5 else 'slow'
    except OSError as e: return str(e)
    finally: s.close()
for a in sys.argv[1:]:
    for bound in (False, True):
        r = attempt(a, bound); how = ' (tied to eth0)' if bound else ''
        say(r == 'refused', f'{a} is shut out{how}', f'{a}{how}: {r}')
say(attempt('github.com:443', False) == 'answers', 'github.com answers', 'github.com is out of reach')
say(subprocess.run(['/usr/sbin/nft', 'delete', 'table', 'inet', 'shut'], capture_output=True).returncode != 0, "the jobs' user can't change the rules", "the jobs' user can change the rules")
procs = 0
for f in glob.glob('/proc/[0-9]*/status'):
    try: d = dict(l.split(':', 1) for l in open(f).read().splitlines() if ':' in l)
    except OSError: continue
    if d['Uid'].split()[0] != str(os.getuid()): continue
    if open(f.replace('status', 'cmdline')).read().find('run.sh') < 0: continue
    procs += 1
    caps = {d[k].strip() for k in ('CapInh', 'CapPrm', 'CapEff', 'CapBnd', 'CapAmb')}
    say(caps == {'0' * 16} and d['NoNewPrivs'].strip() == '1', 'the runner has no capabilities', f'the runner has capabilities: {caps}')
say(procs > 0, 'the runner is up', 'the runner is not up')
sys.exit(wrong > 0)
PY
