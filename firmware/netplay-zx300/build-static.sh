#!/usr/bin/env bash
# Cross-build netplayd using the Rust distribution's static musl and libstd.
# This leaves the target overlay and its manifest alone.
set -euo pipefail
cd "$(dirname "$0")"
T=armv7-unknown-linux-musleabihf
LLVM="${LLVM:-/opt/homebrew/opt/llvm/bin}"
SYSROOT="$(rustc --print sysroot)"
HOST="$(rustc -vV | sed -n 's/^host: //p')"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
export CC_armv7_unknown_linux_musleabihf="$LLVM/clang"
export AR_armv7_unknown_linux_musleabihf="$LLVM/llvm-ar"
export CFLAGS_armv7_unknown_linux_musleabihf="--target=$T -mcpu=cortex-a7 -mfpu=neon-vfpv4 -mfloat-abi=hard"
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_MUSLEABIHF_LINKER="$SYSROOT/lib/rustlib/$HOST/bin/rust-lld"
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_MUSLEABIHF_RUSTFLAGS="-C linker-flavor=ld.lld -C link-self-contained=yes -C target-cpu=cortex-a7 -C target-feature=+crt-static,+neon,+vfp4,+d32 --remap-path-prefix=$PWD=/nextman --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo --remap-path-prefix=$HOME=/home"
cargo build --release --locked --target "$T" "$@"
out="$CARGO_TARGET_DIR/$T/release/netplayd"
"$LLVM/llvm-readelf" -h "$out" | grep -E 'Machine:|Flags:'
file "$out"
shasum -a 256 "$out"
