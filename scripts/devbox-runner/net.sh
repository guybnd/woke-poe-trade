#!/bin/sh
# The container's first program, as root: shuts it out of the home network, then
# starts the runner as a user who can't undo that (no capabilities, and no way to
# gain any). It sits in the container's own network, so the machine's firewall is
# left alone, and it runs at every start. If a route can't be set, nothing starts.
set -e
gateway=$(ip -4 route show default | awk '{ print $3; exit }')
[ -n "$gateway" ]
# The home network, other docker networks, link-local, VPN addresses, and the
# machine itself (the gateway still passes traffic on to the internet).
for range in 10.0.0.0/8 172.16.0.0/12 192.168.0.0/16 169.254.0.0/16 100.64.0.0/10 "$gateway/32"; do
  ip -4 route replace unreachable "$range"
done
export HOME=/home/runner
exec setpriv --reuid runner --regid runner --clear-groups --inh-caps=-all --bounding-set=-all --no-new-privs \
  /opt/woke-guard/start.sh "$@"
