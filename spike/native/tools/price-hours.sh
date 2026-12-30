#!/usr/bin/env bash
# The hourly price job, on the devbox by cron. It fills the price graphs with the hours a player's app was closed.
#   price-hours.sh          asks poe.ninja, adds the hour, and uploads both files
#   price-hours.sh install  puts the program and this script in ~/work/price-hours (from a workspace, after
#                           cargo build --release -p woke-net --example price_hours); again after a change to how prices are read
# The files go to the branch price-hours: one commit, replaced each time, so nothing piles up. Players download them from there
# (crates/net/src/prices/hours.rs): a week of them. Every price of every hour stays on the devbox for good, in
# ~/work/price-hours/archive/<game>/<league>/<ms>.json.gz, for comparing leagues later: never delete that folder.
# price-archive-copy.sh copies it to a private Cloudflare bucket, with the key in ~/homelab/secrets/r2-price-archive.txt.
# .github/workflows/price-hours.yml fails, and mails, when the week or the copy gets old.
set -euo pipefail
home=~/work/price-hours branch=price-hours repo=https://github.com/guybnd/woke-poe-trade.git
if [ "${1:-}" = install ]; then
  here=$(cd "$(dirname "$0")/.." && pwd); mkdir -p "$home/files" "$home/data/poe2" "$home/archive"
  install -m755 "${CARGO_TARGET_DIR:-$here/target}/release/examples/price_hours" "$home/price_hours.new"; mv "$home/price_hours.new" "$home/price_hours"
  install -m755 "$here/tools/price-hours.sh" "$home/price-hours.sh"
  install -m755 "$here/tools/price-archive-copy.sh" "$home/price-archive-copy.sh"
  cp "$here/../../renderer/public/data/poe2/exchange-groups.json" "$home/data/poe2/"
  echo "installed in $home"; exit
fi
cd "$home"; exec 9> lock; flock -n 9 || exit 0
if ! timeout 600 ./price_hours files data archive; then failed=1; fi
find archive -name '*.json' -exec gzip -n {} + || failed=1
if timeout 300 ./price-archive-copy.sh archive ~/homelab/secrets/r2-price-archive.txt archive-copied; then date +%s > files/copied; else failed=1; fi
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
