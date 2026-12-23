#!/bin/bash
# Checks from inside a running runner, as the jobs' user, that it reaches the
# internet and nothing at home. Takes the addresses to try: "address:port ...".
fails=0
open () { timeout 5 bash -c "exec 3<>/dev/tcp/${1%:*}/${1##*:}" 2>/dev/null; }
for a in "$@"; do if open "$a"; then echo "WRONG $a answers"; fails=$((fails + 1)); else echo "ok    $a is out of reach"; fi; done
if open github.com:443; then echo "ok    github.com answers"; else echo "WRONG github.com is out of reach"; fails=$((fails + 1)); fi
if ip route del unreachable 192.168.0.0/16 2>/dev/null; then echo "WRONG the jobs' user can change the routes"; fails=$((fails + 1)); else echo "ok    the jobs' user can't change the routes"; fi
if [ "$(id -u)" != 0 ] && [ "$(awk '/^Cap(Prm|Eff|Bnd|Amb|Inh)/ { print $2 }' /proc/"$(pgrep -o -u runner -f run.sh)"/status | sort -u)" = 0000000000000000 ]; then echo "ok    the runner has no capabilities"; else echo "WRONG the runner has capabilities"; fails=$((fails + 1)); fi
exit $((fails > 0))
