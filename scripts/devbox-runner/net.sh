#!/bin/sh
# The container's first program, as root: shuts it out of the home network, then
# starts the runner as a user who can't undo that (no capabilities, and no way to
# gain any). It sits in the container's own network, so the machine's firewall is
# left alone, and it runs at every start. If the rules can't be set, nothing starts.
set -e
# The home network, docker's networks with the machine itself in them (it still
# passes traffic on to the internet), link-local, VPN addresses, multicast and
# broadcast. Rules, not routes: a program can get around a missing route by
# tying itself to the network card.
nft -f - <<'RULES'
table inet shut
delete table inet shut
table inet shut {
  chain out {
    type filter hook output priority 0; policy accept;
    oif "lo" accept
    ip daddr { 0.0.0.0/8, 10.0.0.0/8, 100.64.0.0/10, 169.254.0.0/16, 172.16.0.0/12, 192.168.0.0/16, 224.0.0.0/3 } reject
    meta nfproto ipv6 reject
  }
}
RULES
export HOME=/home/runner
exec setpriv --reuid runner --regid runner --clear-groups --inh-caps=-all --bounding-set=-all --no-new-privs \
  /opt/woke-guard/start.sh "$@"
