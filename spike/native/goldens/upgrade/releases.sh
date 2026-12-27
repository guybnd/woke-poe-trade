#!/bin/bash
# The settings every release made and saved, into releases.ndjson.gz.
# releases.sh <empty folder> <a renderer/node_modules>
set -u
here=$(cd "$(dirname "$0")" && pwd); work=$1; modules=$2
export WOKE_OUT=$work/releases.ndjson; : > "$WOKE_OUT"
git -C "$here" worktree add --detach -f "$work/tree" HEAD > /dev/null || exit 1
for tag in $(git -C "$here" tag --contains v0.1.0 --sort=creatordate | grep '^v'); do
  git -C "$work/tree" checkout -qf "$tag" && git -C "$work/tree" clean -fdq -e node_modules || exit 1
  ln -sfn "$modules" "$work/tree/renderer/node_modules"
  cp "$here/release.golden.ts" "$work/tree/renderer/zz-release.golden.ts"; cp "$here/releases.mts" "$work/tree/renderer/zz-releases.mts"
  (cd "$work/tree/renderer" && WOKE_TAG=$tag WOKE_RELEASE=$PWD node node_modules/vitest/vitest.mjs run --config zz-releases.mts > "$work/$tag.log" 2>&1) && echo "$tag ok" || echo "$tag FAILED"
done
rm -f "$work/tree/renderer/node_modules"
git -C "$here" worktree remove --force "$work/tree"
sort -u "$WOKE_OUT" | gzip -9n > "$here/releases.ndjson.gz"
wc -l "$WOKE_OUT"
