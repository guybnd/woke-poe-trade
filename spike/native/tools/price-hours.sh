#!/usr/bin/env bash
# The hourly price job, on the devbox by cron. It fills the price graphs with the hours a player's app was closed.
# How it all fits, and a rebuild on a new machine: handbook/price-server.md.
#   price-hours.sh          asks poe.ninja, adds the hour, uploads both files and copies the archive
#   price-hours.sh setup    all it takes on a machine that has nothing of it, or lost some of it: builds, installs, brings back
#                           the week and the archive, and sets the schedule. Can be run again at any time
#   price-hours.sh install  only puts the program and these scripts in ~/work/price-hours (from a workspace, after
#                           cargo build --release -p woke-net --example price_hours); again after a change to how prices are read
# The files go to the branch price-hours: one commit, replaced each time, so nothing piles up. Players download them from there
# (crates/net/src/prices/hours.rs): a week of them. Every price of every hour stays on the devbox for good, in
# ~/work/price-hours/archive/<game>/<league>/<ms>.json.gz, for comparing leagues later: never delete that folder.
# price-archive-copy.sh copies it to a private Cloudflare bucket, with the key in ~/homelab/secrets/r2-price-archive.txt.
# .github/workflows/price-hours.yml fails, and mails, when the week or the copy gets old.
set -euo pipefail
home=~/work/price-hours branch=price-hours repo=https://github.com/guybnd/woke-poe-trade.git
key=~/homelab/secrets/r2-price-archive.txt
here=$(cd "$(dirname "$0")/.." && pwd)

# The week players have now, when this machine has none: without it the next upload would leave them an hour.
week() {
  local g code
  for g in poe1 poe2; do
    [ ! -s "$home/files/$g.json" ] || continue
    code=$(curl -sS --retry 3 --max-time 60 -o "$home/files/$g.new" -w '%{http_code}' "https://raw.githubusercontent.com/guybnd/woke-poe-trade/$branch/$g.json") || code=none
    if [ "$code" = 200 ] && python3 -c 'import json, sys; json.load(open(sys.argv[1]))["times"][0]' "$home/files/$g.new" 2> /dev/null; then
      mv "$home/files/$g.new" "$home/files/$g.json"; echo "$g: the week is back from GitHub"
    elif [ "$code" = 404 ]; then rm -f "$home/files/$g.new"; echo "$g: GitHub has no week of it, a new one starts"
    else rm -f "$home/files/$g.new"; echo "$g: no week here, and GitHub answered $code: nothing is uploaded over it"; return 1; fi
  done
}

install_it() {
  mkdir -p "$home/files" "$home/data/poe2" "$home/archive"
  install -m755 "${CARGO_TARGET_DIR:-$here/target}/release/examples/price_hours" "$home/price_hours.new"; mv "$home/price_hours.new" "$home/price_hours"
  # Moved into place: the job may be reading the old one.
  for s in price-hours.sh price-archive-copy.sh; do install -m755 "$here/tools/$s" "$home/$s.new"; mv "$home/$s.new" "$home/$s"; done
  cp "$here/../../renderer/public/data/poe2/exchange-groups.json" "$home/data/poe2/"
  echo "installed in $home"
}

schedule() {
  local line='7 * * * * PATH=/usr/local/bin:/usr/bin:/bin:$HOME/.local/bin $HOME/work/price-hours/price-hours.sh >> $HOME/work/price-hours/log 2>&1 # woke: hourly prices for the graphs' old
  # Others have lines there too: unread, it isn't written.
  old=$(crontab -l 2>&1) || case "$old" in *"no crontab"*) old=;; *) echo "schedule: $old"; return 1;; esac
  if grep -qF 'price-hours/price-hours.sh' <<< "$old"; then echo "the schedule is there already"; return; fi
  printf '%s\n' ${old:+"$old"} "$line" | crontab -; echo "scheduled: minute 7 of every hour"
}

setup() {
  local c lacks= todo=
  [ ! -f ~/work/rust/env.sh ] || . ~/work/rust/env.sh
  for c in git gh curl python3 flock crontab cc cargo; do command -v "$c" > /dev/null || lacks+=" $c"; done
  [ -z "$lacks" ] || { echo "setup needs:$lacks (handbook/price-server.md, \"What it needs\")"; exit 1; }
  gh auth status > /dev/null 2>&1 || { echo "setup needs GitHub: gh auth login, with an account that may push to $repo"; exit 1; }
  # The version releases are built with, where rustup looks after them.
  local rust; rust=$(sed -n 's/^ARG RUST_VERSION=//p' "$here/../../scripts/devbox-runner/Dockerfile")
  if [ -n "$rust" ] && command -v rustup > /dev/null && [ "$(rustc --version 2> /dev/null | cut -d' ' -f2)" != "$rust" ]; then rustup toolchain install "$rust" --profile minimal; export RUSTUP_TOOLCHAIN=$rust; fi
  local heavy=; [ ! -x ~/work/heavy ] || heavy=~/work/heavy
  (cd "$here" && $heavy cargo build --release -p woke-net --example price_hours)
  mkdir -p "$home"; exec 9> "$home/lock"; flock -w 300 9 || { echo "the job has been running for 5 minutes: try again"; exit 1; }
  install_it
  week
  if [ -s "$key" ]; then (cd "$home" && ./price-archive-copy.sh back archive "$key" archive-copied) || todo="the archive isn't all back: run setup again"
  else todo="$key is missing: the archive stays in Cloudflare and new hours aren't copied there. Make the file, then run setup again"; fi
  schedule
  [ -z "$todo" ] || { echo "NOT DONE: $todo"; exit 1; }
  echo "All set. The first run is at minute 7; then see $home/log."
}

case "${1:-}" in
install) install_it; exit;;
setup) setup; exit;;
'') ;;
*) sed -n '2,/^set /p' "$0" | sed '$d'; exit 2;;
esac

cd "$home"; exec 9> lock; flock -n 9 || exit 0
week
if ! timeout 600 ./price_hours files data archive; then failed=1; fi
find archive -name '*.json' -exec gzip -n {} + || failed=1
if timeout 300 ./price-archive-copy.sh copy archive "$key" archive-copied; then date +%s > files/copied; else failed=1; fi
# PoE 2's may be there when PoE 1's failed.
export GIT_DIR=$home/upload.git GIT_AUTHOR_NAME=woke-poe-trade GIT_AUTHOR_EMAIL=noreply@github.com GIT_COMMITTER_NAME=woke-poe-trade GIT_COMMITTER_EMAIL=noreply@github.com
[ -d "$GIT_DIR" ] || git init -q --bare "$GIT_DIR"
tree=$(for f in files/copied files/poe?.json; do [ -e "$f" ] || continue; printf '100644 blob %s\t%s\n' "$(git hash-object -w "$f")" "$(basename "$f")"; done | sort -t"$(printf '\t')" -k2 | git mktree)
if [ "$tree" != "$(cat uploaded 2>/dev/null || true)" ]; then
  commit=$(git commit-tree "$tree" -m "Prices of the last 7 days, every hour")
  timeout 120 git -c credential.helper= -c credential.helper='!gh auth git-credential' push -q --force "$repo" "$commit:refs/heads/$branch"
  echo "$tree" > uploaded; echo "uploaded $(date -u +%FT%TZ)"
fi
git prune --expire=1.day.ago
exit "${failed:-0}"
