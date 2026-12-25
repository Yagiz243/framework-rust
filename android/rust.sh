#!/bin/sh
# Compile les applications Rust pour Android et les range dans le projet Gradle.
set -e
cd "$(dirname "$0")/.."
NDK="${ANDROID_NDK_LATEST_HOME:-${ANDROID_NDK_HOME:?NDK introuvable}}"
BIN="$NDK/toolchains/llvm/prebuilt/linux-x86_64/bin"
export RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$BIN/aarch64-linux-android26-clang"
export CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_LINKER="$BIN/armv7a-linux-androideabi26-clang"
export CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER="$BIN/x86_64-linux-android26-clang"
for paire in aarch64-linux-android:arm64-v8a armv7-linux-androideabi:armeabi-v7a x86_64-linux-android:x86_64; do
    cible="${paire%%:*}"
    abi="${paire##*:}"
    cargo build --release --target "$cible" -p compteur -p taches -p boutique
    for app in compteur taches boutique; do
        mkdir -p "android/app/src/$app/jniLibs/$abi"
        cp "target/$cible/release/lib$app.so" "android/app/src/$app/jniLibs/$abi/libapp.so"
    done
done
