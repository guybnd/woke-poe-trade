#!/bin/bash
# Throwaway branch: only Settings > About, in both games.
set -e
mkdir -p out/draws
export WOKE_NATIVE_DATA=../../renderer/public WOKE_NATIVE_ASSETS=out/assets
cargo build -p woke-settings-window --example about_win
for g in poe1 poe2; do timeout 90 ./target/debug/examples/about_win.exe out/draws/about-$g.png $g; done
ls -la out/draws
