#!/usr/bin/env bash
# The Linux half of tools/preview.mjs, which has the same words on Windows: start that.
# The app's windows on a screen nobody sees, for work on their look:
#   look.sh pic <file.png> <what...> [-- <mouse and keys>]   one picture, then close
#   look.sh live <what...>    open and stay; code edits show in it as they are saved
#   look.sh do <mouse and keys>    in the live window: xdotool's words, "mousemove 80 60 click 1", "key Escape"
#   look.sh shot <file.png>   a picture of the live window
#   look.sh log | stop
# <what> = a view of tools/preview.mjs [poe1|poe2] [item file]. SCALE=2 for twice the pixels (pic: the default).
# One live window for each copy of the repository. More in crates/look/README.md.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")"
# The tools: LOOK_TOOLS, else a folder "rust" with an env.sh in a folder above, else what is installed.
up() { local d=$PWD; while [ "$d" != / ]; do d=$(dirname "$d"); [ -e "$d/$1" ] && { echo "$d/$1"; return; }; done; true; }
found=$(up rust/env.sh); TOOLS=${LOOK_TOOLS:-${found%/env.sh}}
[ -f "$TOOLS/env.sh" ] && . "$TOOLS/env.sh"
X=$TOOLS/x11/usr
export PATH=$PATH:$X/bin:$TOOLS/dx LD_LIBRARY_PATH=$X/lib/x86_64-linux-gnu${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}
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
  for _ in $(seq 100); do [ -s "$1/display" ] && break; sleep .05; done
  [ -s "$1/display" ] || { echo "no screen:"; cat "$1/screen.log"; exit 1; } >&2
  export DISPLAY=:$(tr -d '\n' < "$1/display")
}
picture() { python3 crates/look/picture.py "$1/Xvfb_screen0" "$2" "$DISPLAY"; }
assets() { [ -d "$WOKE_NATIVE_ASSETS" ] || node tools/assets/pack.mjs; }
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
stop() { gone "$RUN/live/dx.pid"; gone "$RUN/live/screen.pid"; }
live() { [ -f "$RUN/live/dx.pid" ] || { echo "nothing is open: look.sh live <what>" >&2; exit 1; }; export DISPLAY=:$(tr -d '\n' < "$RUN/live/display"); }

cmd=${1:-help}; shift || true
case $cmd in
  pic)
    needs; file=$1; shift
    what=(); while [ $# -gt 0 ] && [ "$1" != -- ]; do what+=("$1"); shift; done; [ $# -gt 0 ] && shift
    assets
    # Nothing changed since the last build: no queue.
    if [ ! -x target/debug/woke-look ] || [ -n "$(find crates Cargo.toml Cargo.lock -newer target/debug/woke-look -type f \( -name '*.rs' -o -name '*.toml' -o -name '*.lock' \) -print -quit)" ]; then
      $HEAVY cargo build -q -p woke-look; touch target/debug/woke-look
    fi
    dir=$RUN/pic-$$; trap 'gone "$dir/app.pid"; gone "$dir/screen.pid"; rm -rf "$dir"' EXIT
    screen "$dir"
    GPUI_X11_SCALE_FACTOR=${SCALE:-2} setsid target/debug/woke-look "${what[@]}" > "$dir/log" 2>&1 & note $! "$dir/app.pid"
    picture "$dir" "$file" || { cat "$dir/log"; exit 1; }
    if [ $# -gt 0 ]; then xdotool "$@"; picture "$dir" "$file"; fi
    ;;
  live)
    needs; need dx 'cargo install dioxus-cli@0.7.10 --locked'
    stop; assets; screen "$RUN/live"
    export LOOK="$*" GPUI_X11_SCALE_FACTOR=${SCALE:-1}
    port=$(python3 -c 'import socket; s = socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1])')
    # The first build waits its turn on a shared machine; the small ones after an edit don't.
    if [ -n "$HEAVY" ]; then
      mkdir -p "$RUN/bin"; rm -f "$RUN/live/up"
      printf '#!/bin/sh\ncase " $* " in *" rustc "*|*" build "*) [ -f "%s" ] || exec "%s" --gb 5 "%s" "$@" ;; esac\nexec "%s" "$@"\n' "$RUN/live/up" "$HEAVY" "$(command -v cargo)" "$(command -v cargo)" > "$RUN/bin/cargo"
      chmod +x "$RUN/bin/cargo"; export PATH=$RUN/bin:$PATH
    fi
    # dx wants a terminal.
    setsid script -qfc "stty cols 200 rows 50; dx serve --desktop --hot-patch --addr 127.0.0.1 --port $port --package woke-look --no-default-features --features ${LOOK_PARTS:-default},hot-reload --interactive false" "$RUN/live/log" > /dev/null 2>&1 < /dev/null & note $! "$RUN/live/dx.pid"
    echo "building; first time takes minutes (look.sh log)"
    picture "$RUN/live" "$RUN/live/first.png"
    touch "$RUN/live/up"
    echo "open: $RUN/live/first.png"
    ;;
  do) live; xdotool "$@" ;;
  shot) live; picture "$RUN/live" "$1" ;;
  follow) needs; exec python3 crates/look/follow.py "$RUN/live" ;;
  log) tail -n "${1:-40}" "$RUN/live/log" ;;
  stop) stop ;;
  *) sed -n '2,11s/^# \{0,1\}//p' "$0" ;;
esac
