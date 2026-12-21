#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
tools="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin"
for pair in aarch64:arm64-v8a x86_64:x86_64; do
 arch=${pair%:*}
 abi=${pair#*:}
 target=$arch-linux-android
 export "CARGO_TARGET_${arch^^}_LINUX_ANDROID_LINKER=$tools/${target}26-clang"
 export RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384"
 cargo build --locked --release --target "$target"
 mkdir -p "out/lib/$abi"
 cp "target/$target/release/libnati_mobile.so" "out/lib/$abi/"
done
