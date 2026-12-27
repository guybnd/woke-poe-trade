# Runs on the devbox, sent there by devbox.mjs: the check of one commit, and does everything still compile for Windows?
#   bash -s <its work folder> <name> <commit> <base> [what check.mjs is asked]
# What it says goes to stderr; the pictures, packed, are all there is on stdout. Ends with 1 when something failed.
# Two folders for the tests: two checks at a time, a third waits. Compiling goes one at a time, in the folder this
# workspace had last: in one for all, each check compiled again whatever differs from somebody else's branch.
set -uo pipefail
work=$1 name=$2 commit=$3 base=$4; shift 4
repo=$work/native-checks
exec 3>&1 1>&2
trap 'git -C $repo update-ref -d refs/checks/$name; rm -f /tmp/check-$name.*' EXIT
# Stopped on the laptop, it stops here too: else it would hold its folder, and the memory it asked for, to the end.
trap 'exit 143' TERM
# The programs for Windows go to the public repository, and a compiler writes its folders into what it makes: these
# say nothing about anybody. Three, and which workspace has which, as for the check of the whole.
neutral=${WOKE_NEUTRAL:-/var/tmp/woke}
me=$$ up=$PPID; [ "${1:-}" != --ahead ] && [ $up -gt 1 ] && ( while kill -0 $me 2> /dev/null; do kill -0 $up 2> /dev/null || kill -TERM -- -$me; sleep 2; done ) &
turn () { exec 9> "$1.lock"; flock -n 9 || { echo "Another check has the devbox: this one is next."; flock 9; }; }
# A short check may use the whole machine; long compiles there take 4 (lane.sh).
export CARGO_BUILD_JOBS=14
# What passed in one of the folders passed in the other.
export WOKE_PASSED=$repo/.git/woke-passed
. $work/rust/env.sh
# The answers the tests compare with were recorded in this time zone.
export TZ=Australia/Sydney VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json WOKE_NATIVE_KEPT=$work/native-kept WOKE_HEAVY=short CARGO_PROFILE_QUICK_DEBUG=false CARGO_TERM_COLOR=never

# What compiled once does so again: the same files, but for words and the scripts beside the app, and the same compiler.
compiled=$repo/.git/woke-compiled
files=$(git -C $repo ls-tree -r "$commit" | grep -vP '\t(release-notes|handbook|\.claude|\.github)/|\tspike/native/(tools/)?[^/]+\.(md|mjs|sh)$')
same=; [ -n "$files" ] && same=$(printf '%s\n' "$(rustc -V)" "$files" | sha256sum | cut -d' ' -f1)
known () { [ -n "$same" ] && grep -qxF "$same" $compiled 2> /dev/null; }

# Where the programs are compiled, and with what. The same for whoever does it, or all would be compiled again.
apart () { homes=($neutral/1 $neutral/2 $neutral/3); mkdir -p $neutral && ln -sfn $work/rust/cargo $neutral/cargo && export CARGO_HOME=$neutral/cargo; }
windows () { export GPUI_SHADERS_DIR=$work/native-installer-tmp/fxc/out CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER=x86_64-w64-mingw32-clang PATH=$(ls -d $work/native-builds-tmp/mingw/*/bin | head -1):$PATH; }
programs () { echo cargo test --no-run --profile quick --tests --message-format=json-render-diagnostics $(node tools/built.mjs --packages "$1") --target x86_64-pc-windows-gnullvm; }

compiles () {
  [ -z "$programs" ] && known && { echo before > /tmp/check-$name.turn; return 0; }
  local homes=($repo $repo-2 $repo-3) turns=$repo
  # The programs have a turn of their own, or everybody's check would wait for them: minutes, after others have joined.
  if [ -n "$programs" ]; then turns=$neutral/programs; apart || return 1; fi
  turn $turns; date +%s > /tmp/check-$name.turn
  # Another check may have compiled the very same meanwhile.
  [ -z "$programs" ] && known && { echo before > /tmp/check-$name.turn; return 0; }
  local who=${name%-*} at= d
  for d in ${homes[@]}; do [ "$(cat $d.last 2> /dev/null)" = "$who" ] && at=$d; done
  # Else the one unused the longest, one never used first.
  [ -n "$at" ] || at=$(for d in ${homes[@]}; do echo "$(stat -c %Y $d.last 2> /dev/null || echo 0) $d"; done | sort -n | head -1 | cut -d' ' -f2)
  echo "$who" > $at.last
  [ -d $at ] || git -C $repo worktree add -q --detach $at "$commit"
  cd $at && git checkout -q --detach -f "$commit" && cd spike/native || return 1
  windows
  [ -z "$programs" ] || { build; return; }
  # Always the whole app: a single crate is built with other settings and starts over.
  $work/heavy --gb 5 cargo check --workspace --all-targets --keep-going --target x86_64-pc-windows-gnullvm > /tmp/check-$name.windows 2>&1 || return 1
  [ -z "$same" ] || echo "$same" >> $compiled
}
# The test programs for Windows, packed on stdout as soon as they are there: GitHub's machine runs them (built.mjs).
build () {
  local t=$(date +%s)
  $work/heavy --gb 5 $(programs "$programs") > /tmp/check-$name.said 2> /tmp/check-$name.built || return 1
  node tools/built.mjs --pack "$programs" /tmp/check-$name.said "$(git rev-parse --show-toplevel)" > /tmp/check-$name.list && tar --format=ustar --owner=0 --group=0 --numeric-owner -czf - -T /tmp/check-$name.list >&3 || return 1
  echo "  programs $(printf %5d $(( $(date +%s) - t ))) s  $programs, compiled for Windows"
}
# After a merge (ahead.mjs): the programs of that commit in each of the three folders, the one a newcomer gets first.
# A check has its lock's file open, waiting for it or not. Whoever waits for room on the machine is there before this too.
wanted () { local p; for p in $(exec 9>&-; fuser $work/native-tests.lock $work/native-tests-2.lock $repo.lock $neutral/programs.lock 2> /dev/null); do [ $p = $$ ] || return 0; done; [ -n "$(exec 9>&-; slots 2> /dev/null | awk '/^Waiting/ { w = 1; next } /^$/ { w = 0 } w && !/ionice|  waits for: /')" ]; }
prepare () { # <folder> <commit> <what tells its files>
  while wanted; do [ $SECONDS -lt 7200 ] || exit 0; sleep 5; done
  exec 9> $neutral/programs.lock; flock -n 9 || return 1
  [ -d $1 ] || git -C $repo worktree add -q --detach $1 "$2"
  cd $1 && git checkout -q --detach -f "$2" && cd spike/native || exit 1
  local line=$(programs app) from=$(date +%s) p code
  WOKE_HEAVY=long setsid $work/heavy --gb 5 nice -n 19 ionice -c 3 $line > /dev/null 2> $neutral/ahead.said 9>&- 8>&- & p=$!
  while kill -0 $p 2> /dev/null; do
    if wanted; then kill -TERM -- -$p; wait $p 2> /dev/null; exec 9>&-; echo "$(date +%T) $1 gives way after $(( $(date +%s) - from )) s"; return 1; fi
    sleep 1
  done
  # What doesn't compile is told by the check that comes upon it. 75: no memory for it now.
  wait $p; code=$?; [ $code != 75 ] || return 1
  echo "$(date +%T) $1 has $(git log -1 --format=%h): code $code, $(grep -c Compiling $neutral/ahead.said) compiled in $(( $(date +%s) - from )) s"; exec 9>&-
  echo "$3" > $1.ahead
}
if [ "${1:-}" = --ahead ]; then
  apart && windows; echo "$commit ${same:-$commit}" > $neutral/ahead.next
  # One at a time: the one that is at it takes the newest commit next.
  exec 8> $neutral/ahead.lock; flock -n 8 || exit 0
  exec > $neutral/ahead.log 2>&1
  while :; do
    read -r next files < $neutral/ahead.next; at=
    for d in $(for d in ${homes[@]}; do echo "$(stat -c %Y $d.last 2> /dev/null || echo 0) $d"; done | sort -n | cut -d' ' -f2); do [ "$(cat $d.ahead 2> /dev/null)" = "$files" ] || { at=$d; break; }; done
    [ -n "$at" ] || exit 0
    prepare $at $next $files || sleep 5
  done
fi
programs=; for a in "$@"; do case $a in --programs=*) programs=${a#*=};; esac; done
if [ -n "$programs" ]; then
  # What doesn't compile for Windows is told by the check of the whole, which runs after this.
  compiles || { grep -E '^error' -A12 /tmp/check-$name.built | head -40; exit 1; }
  exit 0
fi
from=$(date +%s)
( compiles; echo "$? $(( $(date +%s) - from ))" > /tmp/check-$name.code ) & compiling=$!

whole () {
  wait $compiling
  read -r windows took < /tmp/check-$name.code
  local turn; read -r turn < /tmp/check-$name.turn
  if [ "$turn" = before ]; then echo "  windows      0 s  the very same code compiled before"; return 0; fi
  local waited=$((turn - from)); took=$((took - waited))
  if [ "$windows" = 0 ]; then echo "  windows  $(printf %5d "$took") s  the whole app and all tests compile$([ $waited -gt 2 ] && echo ", after $waited s of waiting for another check's")"; return 0; fi
  grep -E '^error' -A12 /tmp/check-$name.windows | head -120 || tail -20 /tmp/check-$name.windows
  echo "FAILED: it doesn't compile for Windows ($took s)"; return 1
}
# Every test passed before, and nothing since could change one: no need to wait for a folder.
case " $* " in *" --compile "*) whole; exit;; esac

# Whichever is free first.
said=; while :; do
  for here in $work/native-tests $work/native-tests-2; do exec 9> $here.lock; flock -n 9 && break 2; done
  [ -n "$said" ] || echo "Two checks have the devbox: this one is next."; said=1; sleep 1
done
[ -d $here ] || git -C $repo worktree add -q --detach $here "$commit"
cd $here && git checkout -q --detach -f "$commit" && cd spike/native && rm -rf out/check || exit 3
mkdir -p out
if ! cmp -s $here/renderer/package-lock.json out/assets.lock; then
  $work/heavy bash -c 'cd ../../renderer && npm ci --ignore-scripts --no-audit --no-fund > /dev/null' && cp $here/renderer/package-lock.json out/assets.lock
fi
# New art too, else it is blank in the pictures.
node tools/assets/pack.mjs --if-changed > /dev/null
# What the tests write is thrown away after, so nothing waits until it is safe on the disk: with others compiling, the
# tests of live took over 5 minutes for that, and 8 seconds without.
WOKE_CHECK_AWAY=1 WOKE_SHAKY=$work/native-shaky.txt $work/heavy --gb 6 $(command -v eatmydata) node tools/check.mjs --base "$base" --no-check "$@"
code=$?
whole || { [ $code = 0 ] && code=1; }
# Over the network as few bytes as possible (parcel.mjs); on this machine as they are.
[ -d out/check ] && if [ -n "${WOKE_FAR:-}" ]; then node tools/parcel.mjs out/check >&3; else tar -C out/check -c . >&3; fi
# Over 60 GB it starts afresh, so it never fills the disk.
for t in $repo $repo-2 $repo-3 $neutral/1 $neutral/2 $neutral/3 $here; do
  [ -d $t ] || continue
  [ -n "$(find $t.sized -mtime -1 2> /dev/null)" ] && continue; touch $t.sized # Once a day: counting takes a while.
  gb=$(du -s --block-size=1G $t/spike/native/target 2> /dev/null | cut -f1); [ "${gb:-0}" -gt 60 ] && rm -rf $t/spike/native/target
done
exit $code
