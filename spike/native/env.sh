# Source this before cargo: toolchain lives in C:\GitHub\woke\tools, nothing on the system PATH.
export CARGO_HOME='C:\GitHub\woke\tools\rust\cargo' RUSTUP_HOME='C:\GitHub\woke\tools\rust\rustup'
export PATH="/c/GitHub/woke/tools/rust/cargo/bin:/c/GitHub/woke/tools/llvm-mingw/bin:$PATH"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-8}"
export GPUI_SHADERS_DIR="$(cygpath -w /c/GitHub/woke/wt/native-spike/spike/native/out/shaders)"
