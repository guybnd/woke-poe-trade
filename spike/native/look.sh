#!/usr/bin/env bash
# What tools/preview.mjs needs on Linux: the tools, and a screen nobody sees for its window. Start that one instead;
# "look.sh live <view>" does it too. Here for itself:
#   look.sh tools <command...>         runs it with the tools
#   look.sh within <command...>        and with a screen of its own, where the open window is
#   look.sh pic <file.png> <program> <view...>   a picture of that window, then it closes. SCALE=1 for its real size
#   look.sh shot <file.png>            the open window
#   look.sh follow                     every new picture of the open window (crates/look/follow.py)
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")"
# The tools: LOOK_TOOLS, else a folder "rust" with an env.sh in a folder above, else what is installed.
up() { local d=$PWD; while [ "$d" != / ]; do d=$(dirname "$d"); [ -e "$d/$1" ] && { echo "$d/$1"; return; }; done; true; }
found=$(up rust/env.sh); TOOLS=${LOOK_TOOLS:-${found%/env.sh}}
[ -f "$TOOLS/env.sh" ] && . "$TOOLS/env.sh"
X=$TOOLS/x11/usr
export PYTHONDONTWRITEBYTECODE=1 PATH=$PATH:$X/bin LD_LIBRARY_PATH=$X/lib/x86_64-linux-gnu${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}
export WOKE_NATIVE_DATA=$(readlink -f ../../renderer/public) WOKE_NATIVE_ASSETS=${WOKE_NATIVE_ASSETS:-$PWD/out/assets}
export VK_ICD_FILENAMES=${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}
HEAVY=$(command -v heavy || up heavy)
# In one line, what is missing and how to get it.
need() { command -v "$1" > /dev/null || { echo "$1 is missing: $2" >&2; exit 1; }; }
needs() {
  need cargo 'install Rust from https://rustup.rs'
  need node 'install Node.js'
  need Xvfb 'install the package xvfb'
  need xdotool 'install the package xdotool'
  python3 -c 'import PIL' 2> /dev/null || { echo 'Pillow is missing: install the package python3-pil' >&2; exit 1; }
}
RUN=$PWD/target/look
mkdir -p "$RUN"

# A screen of our own in folder $1; sets DISPLAY. Its picture is the file Xvfb_screen0 there.
screen() {
  mkdir -p "$1"
  : > "$1/display"
  setsid Xvfb -displayfd 3 -screen 0 3200x1800x24 -fbdir "$1" -nolisten tcp 3> "$1/display" > "$1/screen.log" 2>&1 &
  note $! "$1/screen.pid"
  # Seconds on a busy machine.
  for _ in $(seq 600); do [ -s "$1/display" ] && break; kill -0 $! 2>/dev/null || break; sleep .05; done
  [ -s "$1/display" ] || { gone "$1/screen.pid"; echo "no screen:"; cat "$1/screen.log"; exit 1; } >&2
  export DISPLAY=:$(tr -d '\n' < "$1/display")
}
picture() { python3 crates/look/picture.py "$1/Xvfb_screen0" "$2" "$DISPLAY"; }
# A process is kept with the moment it started, so an old note never ends a stranger that got its number.
born() { awk '{ sub(/.*\) /, ""); print $20 }' "/proc/$1/stat" 2>/dev/null || true; }
note() { echo "$1 $(born "$1")" > "$2"; }
gone() {
  local pid at
  [ -f "$1" ] || return 0
  read -r pid at < "$1" || true
  if [ -n "${at:-}" ] && [ "$(born "$pid")" = "$at" ]; then kill -- "-$pid" 2>/dev/null || true; fi
  rm -f "$1"
}
cmd=${1:-}; [ $# -gt 0 ] && shift
case $cmd in
  tools) needs; export HEAVY LOOK_WITHIN=1; exec "$@" ;;
  within)
    needs; node tools/preview.mjs stop > /dev/null; gone "$RUN/screen/screen.pid"
    screen "$RUN/screen"
    export GPUI_X11_SCALE_FACTOR=${SCALE:-1} HEAVY LOOK_WITHIN=1
    "$@" & child=$!
    # Whichever way it ends, its screen goes too.
    trap 'kill -TERM $child 2>/dev/null || true' INT TERM HUP
    code=0; wait $child || code=$?
    while kill -0 $child 2>/dev/null; do wait $child || code=$?; done
    gone "$RUN/screen/screen.pid"; exit $code
    ;;
  pic)
    needs; file=$1 program=$2; shift 2
    dir=$RUN/pic-$$; trap 'gone "$dir/app.pid"; gone "$dir/screen.pid"; rm -rf "$dir"' EXIT
    screen "$dir"
    GPUI_X11_SCALE_FACTOR=${SCALE:-2} setsid "$program" "$@" < /dev/null > "$dir/log" 2>&1 & app=$!; note $app "$dir/app.pid"
    # It says so once the words of LOOK_DO are done.
    for _ in $(seq 600); do grep -q '^look ' "$dir/log" && break; kill -0 $app 2>/dev/null || break; sleep .1; done
    grep -q '^look done' "$dir/log" || { cat "$dir/log" >&2; exit 1; }
    picture "$dir" "$file"
    ;;
  shot) [ -f "$RUN/screen/display" ] || { echo "Nothing is open." >&2; exit 1; }; export DISPLAY=:$(tr -d '\n' < "$RUN/screen/display"); picture "$RUN/screen" "$1" ;;
  follow) needs; exec python3 crates/look/follow.py "$RUN/screen" ;;
  live) exec node tools/preview.mjs "$@" ;;
  *) exec node tools/preview.mjs ${cmd:+"$cmd"} "$@" ;;
esac
