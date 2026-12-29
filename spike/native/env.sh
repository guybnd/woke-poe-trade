# Source this before cargo, in Git Bash.
if [ -e /c/GitHub/woke/tools/rust/cargo/bin/cargo.exe ]; then
  # The laptop: the toolchain lives in C:\GitHub\woke\tools, nothing on the system PATH.
  export CARGO_HOME='C:\GitHub\woke\tools\rust\cargo' RUSTUP_HOME='C:\GitHub\woke\tools\rust\rustup'
  export PATH="/c/GitHub/woke/tools/rust/cargo/bin:/c/GitHub/woke/tools/llvm-mingw/bin:$PATH"
  export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-8}"
  export GPUI_SHADERS_DIR="$(cygpath -w /c/GitHub/woke/wt/native-spike/spike/native/out/shaders)"
else
  # Any other PC, as Guy's: Rust from rustup, and fxc.exe for the shaders from the newest Windows SDK.
  fxc=$(ls -d "/c/Program Files (x86)/Windows Kits/10/bin"/10.*/x64/fxc.exe 2> /dev/null | sort -V | tail -1)
  export PATH="$HOME/.cargo/bin${fxc:+:${fxc%/fxc.exe}}:$PATH"
  # The version releases are built with, as the devbox and GitHub have it. rustup fetches it when it isn't there.
  export RUSTUP_TOOLCHAIN=$(sed -n 's/^ARG RUST_VERSION=//p' "$(dirname "${BASH_SOURCE[0]}")/../../scripts/devbox-runner/Dockerfile" | tr -d '\r')
  export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-12}"
  [ -n "$fxc" ] || echo "env.sh: no fxc.exe found. Install the Windows SDK, or the app's shaders can't be built." >&2
  unset fxc
fi
