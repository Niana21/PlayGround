#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

if [[ -n "${JAVA_HOME:-}" && ! -x "$JAVA_HOME/bin/javac" ]]; then
  echo 'JAVA_HOME must point to a full JDK, not a JRE (bin/javac is required).' >&2
  exit 2
fi
if ! command -v javac >/dev/null; then
  echo 'Install a full JDK compatible with the Android Gradle Plugin and set JAVA_HOME/PATH before building Android.' >&2
  exit 2
fi
: "${ANDROID_HOME:?Set ANDROID_HOME to the Android SDK directory}"

export ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-$ANDROID_HOME/ndk/28.2.13676358}"
export ANDROID_NDK_ROOT="$ANDROID_NDK_HOME"
export ANDROID_SDK_ROOT="$ANDROID_HOME"
TOOLCHAIN="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64"
if [[ "$OSTYPE" == darwin* ]]; then
  TOOLCHAIN="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/darwin-x86_64"
fi
if [[ ! -x "$TOOLCHAIN/bin/aarch64-linux-android26-clang" ]]; then
  echo "Android NDK toolchain not found: $TOOLCHAIN" >&2
  exit 2
fi

export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$TOOLCHAIN/bin/aarch64-linux-android26-clang"
export CC_aarch64_linux_android="$CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER"
export AR_aarch64_linux_android="$TOOLCHAIN/bin/llvm-ar"
export CXX_aarch64_linux_android="$TOOLCHAIN/bin/aarch64-linux-android26-clang++"

FEATURES=android
if [[ "${GLES:-0}" == 1 ]]; then
  echo 'GLES build is experimental; manifest still requires Vulkan. Do not distribute without reviewing device requirements.' >&2
  FEATURES=android,gles
fi

mkdir -p artifacts
cargo build --locked -p emberfield --lib \
  --target aarch64-linux-android \
  --profile android \
  --no-default-features \
  --features "$FEATURES" \
  -j "${CARGO_BUILD_JOBS:-2}"

DEST=android/app/src/main/jniLibs/arm64-v8a
mkdir -p "$DEST"
cp "${CARGO_TARGET_DIR:-target}/aarch64-linux-android/android/libemberfield.so" "$DEST/"

GRADLE_ARGS=()
if [[ "${GRADLE_OFFLINE:-0}" == 1 ]]; then
  GRADLE_ARGS+=(--offline)
fi
export JAVA_OPTS="${JAVA_OPTS:--Xms16m -Xmx64m -XX:+UseSerialGC -XX:ReservedCodeCacheSize=32m}"

# One Gradle invocation avoids starting and stopping two single-use JVMs.
# clean runs before both packaging tasks; --stacktrace keeps CI failure diagnostics.
(
  cd android
  ./gradlew "${GRADLE_ARGS[@]}" --no-daemon --stacktrace --console=plain \
    --max-workers=1 clean assembleDebug bundleRelease
)

cp android/app/build/outputs/apk/debug/app-debug.apk \
  artifacts/emberfield-0.77.0-arm64-debug.apk
cp android/app/build/outputs/bundle/release/app-release.aab \
  artifacts/emberfield-0.77.0-arm64-unsigned.aab

echo 'Debug APK is for testing. AAB is unsigned and NOT ready for store upload.'
