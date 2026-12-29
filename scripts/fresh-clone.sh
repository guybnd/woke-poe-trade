#!/bin/bash
# Brings the main clone up to the newest master. Threads start in it and read its CLAUDE.md: a stale one kept
# them on a branch that was given up days before. The first step of every feature (CLAUDE.md), on the devbox
# part of `lane.sh take`.
#   scripts/fresh-clone.sh [folder]
# Only a clone that is on master, and never by force: with own commits or a changed file in the way it says so
# and leaves everything as it is. What it prints, the session reads.
cd "${1:-$(dirname "${BASH_SOURCE[0]}")/..}" || exit 0
[ "$(git symbolic-ref -q --short HEAD)" = master ] || exit 0
export GIT_TERMINAL_PROMPT=0
timeout 20 git fetch -q --prune origin 2> /dev/null || { echo "The clone could not be compared with GitHub: its CLAUDE.md may be old."; exit 0; }
was=$(git rev-parse HEAD); behind=$(git rev-list --count HEAD..origin/master)
[ "$behind" != 0 ] || exit 0
if git merge -q --ff-only origin/master > /dev/null 2>&1; then
  echo "The clone was $behind commits behind master and is up to date now."
  git diff --quiet "$was" HEAD -- CLAUDE.md || echo "CLAUDE.md changed with it: read it again before you start, the one you were given may be the old one."
else echo "The clone is $behind commits behind master and could not be brought up to date (own commits, or changed files in the way). The rules that count: git show origin/master:CLAUDE.md"; fi
exit 0
