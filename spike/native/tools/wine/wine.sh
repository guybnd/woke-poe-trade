#!/usr/bin/env bash
# Wine with a folder and a screen of its own: W_NO is the worker's number, W_DIR where all of it is kept.
D=$((100 + W_NO)); mkdir -p "$W_DIR"
export WINEPREFIX=$W_DIR/prefix-$W_NO WINEDEBUG=${WINEDEBUG:--all} WINEDLLOVERRIDES="mscoree=;mshtml=;winemenubuilder.exe=" DISPLAY=:$D
unset WAYLAND_DISPLAY
if [ ! -S /tmp/.X11-unix/X$D ]; then (setsid ${XVFB:-Xvfb} :$D -screen 0 2560x1440x24 -nolisten tcp >/dev/null 2>&1 &); sleep 2; fi
exec ${WINE:-wine} "$@"
