#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/../service"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
T=armv7-unknown-linux-musleabihf
LLVM="${LLVM:-/opt/homebrew/opt/llvm/bin}"
export CC_armv7_unknown_linux_musleabihf="$LLVM/clang"
export AR_armv7_unknown_linux_musleabihf="$LLVM/llvm-ar"
export CFLAGS_armv7_unknown_linux_musleabihf="--target=$T -mcpu=cortex-a7 -mfpu=neon-vfpv4 -mfloat-abi=hard"
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_MUSLEABIHF_LINKER="$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/rust-lld"
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_MUSLEABIHF_RUSTFLAGS="-C linker-flavor=ld.lld -C link-self-contained=yes -C target-cpu=cortex-a7 -C target-feature=+crt-static --remap-path-prefix=$PWD=/aya-apps --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo --remap-path-prefix=$HOME=/home"
cargo build --locked --release --target "$T" "$@"
