#!/usr/bin/env bash
# Build the requested installable APK first. No AAB/source archive is required.
set -euo pipefail
cd "$(dirname "$0")/.."
: "${ANDROID_HOME:?Set ANDROID_HOME}"
: "${JAVA_HOME:?Set JAVA_HOME to JDK21}"
: "${EMBERFIELD_DEBUG_KEYSTORE:?Use the existing development key; never silently generate a replacement}"
test -f "$EMBERFIELD_DEBUG_KEYSTORE"
test -x "$JAVA_HOME/bin/javac"
export ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-$ANDROID_HOME/ndk/28.2.13676358}"
export ANDROID_NDK_ROOT="$ANDROID_NDK_HOME" ANDROID_SDK_ROOT="$ANDROID_HOME"
TC="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$TC/bin/aarch64-linux-android26-clang"
export CC_aarch64_linux_android="$CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER"
export AR_aarch64_linux_android="$TC/bin/llvm-ar"
export CXX_aarch64_linux_android="$TC/bin/aarch64-linux-android26-clang++"
cargo build --locked -p emberfield --lib --target aarch64-linux-android --profile android --no-default-features --features android -j "${CARGO_BUILD_JOBS:-2}"
DEST=android/app/src/main/jniLibs/arm64-v8a
mkdir -p "$DEST"
cp "${CARGO_TARGET_DIR:-target}/aarch64-linux-android/android/libemberfield.so" "$DEST/"
export JAVA_OPTS="${JAVA_OPTS:--Xms16m -Xmx64m -XX:+UseSerialGC -XX:ReservedCodeCacheSize=32m}"
ARGS=()
if [[ "${GRADLE_OFFLINE:-0}" == 1 ]]; then ARGS+=(--offline); fi
(cd android && ./gradlew "${ARGS[@]}" --no-daemon clean assembleDebug)
cp android/app/build/outputs/apk/debug/app-debug.apk ../EMBERFIELD-0.30.0.apk
printf 'BUILT %s\n' "$(cd .. && pwd)/EMBERFIELD-0.30.0.apk"
