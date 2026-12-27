#!/bin/bash
# Rust, a C compiler and the Linux libraries for the native app's check, for a runner whose image has
# none of them yet. Runs inside a job, as the job's own user, and writes only to the folder given:
#
#   source native-tools.sh /runner/native/tools
#
# Rust comes from static.rust-lang.org with the checksum the Dockerfile has. The rest are Ubuntu's own
# packages: apt checks them against Ubuntu's signature, and they are only unpacked, never installed.
# With a newer image, which has them, it does nothing.
if ! command -v cc > /dev/null || ! command -v cargo > /dev/null; then
  T=$1 here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
  version=$(sed -n 's/^ARG RUST_VERSION=//p' "$here/Dockerfile" | tr -d '\r')
  sha=$(sed -n 's/^ARG RUST_SHA256=//p' "$here/Dockerfile" | tr -d '\r')
  packages=$(grep -oP '(?<=--no-install-recommends )build-essential .*(?= \\)|^ +libwayland-dev .*(?= \\)' "$here/Dockerfile" | tr '\n' ' ') || true
  if [ -z "$version" ] || [ -z "$sha" ] || [ -z "$packages" ]; then
    echo "scripts/devbox-runner/Dockerfile here doesn't name Rust and the packages for the native check: take it from the same branch as native-tools.sh."; return 1; fi
  key=$(cat "$here/Dockerfile" "${BASH_SOURCE[0]}" | sha256sum | cut -c1-64)
  if [ "$(cat "$T/ready" 2> /dev/null)" != "$key" ]; then (
    set -euo pipefail
    rm -rf "$T"; mkdir -p "$T"/{lists/partial,debs,cache/archives/partial,root/usr/{bin,sbin,lib,lib64}}
    cd "$T/debs"
    apt () { apt-get -q -o Dir::State::Lists="$T/lists" -o Dir::Cache="$T/cache" -o Debug::NoLocking=1 -o APT::Sandbox::User= "$@"; }
    apt update > /dev/null
    # What this container lacks, with all that it needs.
    apt install -s --no-install-recommends $packages | awk '/^Inst / { print $2 }' > ../missing
    apt download $(cat ../missing) > /dev/null
    for l in bin sbin lib lib64; do ln -s usr/$l "$T/root/$l"; done
    for d in *.deb; do dpkg-deb --fsys-tarfile "$d" | tar x -C "$T/root" --keep-directory-symlink --no-same-owner; done
    # The container's own libraries, so that the compiler finds both in one place.
    for d in lib/x86_64-linux-gnu lib64; do
      mkdir -p "$T/root/usr/$d"
      for f in /usr/$d/*; do [ -e "$T/root/usr/$d/${f##*/}" ] || ln -s "$f" "$T/root/usr/$d/"; done
    done
    cd "$T"; curl -fsSLo rust.tar.xz "https://static.rust-lang.org/dist/rust-$version-x86_64-unknown-linux-gnu.tar.xz"
    echo "$sha  rust.tar.xz" | sha256sum -c - > /dev/null
    mkdir unpacked && tar xJf rust.tar.xz -C unpacked --strip-components 1
    unpacked/install.sh --prefix="$T/rust" --disable-ldconfig --components=rustc,cargo,rust-std-x86_64-unknown-linux-gnu > /dev/null
    mkdir bin
    for c in gcc g++; do printf '#!/bin/sh\nexec %s --sysroot=%s "$@"\n' "$T/root/usr/bin/$c" "$T/root" > bin/$c; done
    ln -s gcc bin/cc; ln -s g++ bin/c++; chmod +x bin/*
    rm -rf unpacked rust.tar.xz debs cache lists
    echo "$key" > ready
  )
  [ "$(cat "$T/ready" 2> /dev/null)" = "$key" ] || { echo "The tools for the native check couldn't be fetched or unpacked: see above."; return 1; }; fi
  export PATH="$T/bin:$PATH:$T/rust/bin:$T/root/usr/bin"
  export LD_LIBRARY_PATH="$T/root/usr/lib/x86_64-linux-gnu"
  export PKG_CONFIG_SYSROOT_DIR="$T/root" PKG_CONFIG_LIBDIR="$T/root/usr/lib/x86_64-linux-gnu/pkgconfig:$T/root/usr/share/pkgconfig"
  export VK_DRIVER_FILES=$(ls "$T"/root/usr/share/vulkan/icd.d/lvp_icd*.json | head -1)
fi
