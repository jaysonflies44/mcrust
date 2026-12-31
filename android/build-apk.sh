#!/usr/bin/env bash
# McRust B3 shell APK build — manual aapt2/d8/zipalign/apksigner, no Gradle.
# Verified 2026-12-30 on this host (see BUILDING.md / ANDROID.md).
#
# Inputs (all local, offline):
#   cargo/rustc at ~/.cargo/bin, aarch64-linux-android target installed
#   Android SDK build-tools 34.0.0 + platform android-34 ($ANDROID_HOME)
#   Android NDK r28c ($ANDROID_NDK_HOME, default ~/workspace/android-toolchain)
# Output: McRust_<versionName>.apk in the project root (signed, zipaligned).
#
# Signing: android/mcrust.keystore is generated locally on first run if
# absent and is for Jayson's own builds/source zip only. The password
# comes from $MCRUST_KEYSTORE_PASSWORD (a documented local-dev default is
# used when unset so the script is runnable as-is). SCRUB the keystore
# and password before sharing this project with anyone else.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

export PATH="$HOME/.cargo/bin:$PATH"
ANDROID_HOME="${ANDROID_HOME:-$HOME/android-sdk}"
ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-$HOME/workspace/android-toolchain/android-ndk-r28c}"
BUILD_TOOLS="$ANDROID_HOME/build-tools/34.0.0"
ANDROID_JAR="$ANDROID_HOME/platforms/android-34/android.jar"
NDK_BIN="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin"
# API 24 matches minSdkVersion in android/AndroidManifest.xml.
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$NDK_BIN/aarch64-linux-android24-clang"
export CC_aarch64_linux_android="$NDK_BIN/aarch64-linux-android24-clang"
export AR_aarch64_linux_android="$NDK_BIN/llvm-ar"

for tool in "$BUILD_TOOLS/aapt2" "$BUILD_TOOLS/d8" "$BUILD_TOOLS/zipalign" \
            "$BUILD_TOOLS/apksigner" "$ANDROID_JAR" \
            "$CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER"; do
    [ -e "$tool" ] || { echo "missing: $tool" >&2; exit 1; }
done

BUILD="$ROOT/android/build"
rm -rf "$BUILD"
mkdir -p "$BUILD/classes" "$BUILD/dex" "$BUILD/stage/lib/arm64-v8a"

echo "== cargo build (aarch64-linux-android, release, offline)"
cargo build --offline --release --target aarch64-linux-android --lib
cp "target/aarch64-linux-android/release/libmcrust.so" "$BUILD/stage/lib/arm64-v8a/"
"$NDK_BIN/llvm-strip" "$BUILD/stage/lib/arm64-v8a/libmcrust.so"

echo "== javac + d8 (plain Java Activity, no Gradle dependencies)"
javac -cp "$ANDROID_JAR" -d "$BUILD/classes" \
    android/java/dev/mcrust/McRustActivity.java
# shellcheck disable=SC2046
"$BUILD_TOOLS/d8" --release --lib "$ANDROID_JAR" --output "$BUILD/dex" \
    $(find "$BUILD/classes" -name '*.class')
cp "$BUILD/dex/classes.dex" "$BUILD/stage/"

echo "== aapt2 link (manifest only; no resources yet)"
"$BUILD_TOOLS/aapt2" link -o "$BUILD/unsigned.apk" \
    -I "$ANDROID_JAR" --manifest android/AndroidManifest.xml

echo "== add classes.dex + lib/arm64-v8a/libmcrust.so (stored, for zipalign -p)"
python3 - "$BUILD/unsigned.apk" "$BUILD/stage" <<'PYEOF'
import os, sys, zipfile
apk, stage = sys.argv[1], sys.argv[2]
with zipfile.ZipFile(apk, "a") as z:
    existing = set(z.namelist())
    for rel in ["classes.dex", "lib/arm64-v8a/libmcrust.so"]:
        assert rel not in existing, f"duplicate entry {rel}"
        # Stored (uncompressed) so zipalign can page-align the .so.
        z.write(os.path.join(stage, rel), rel, zipfile.ZIP_STORED)
PYEOF

echo "== zipalign + sign"
"$BUILD_TOOLS/zipalign" -f -p 4 "$BUILD/unsigned.apk" "$BUILD/aligned.apk"

KEYSTORE="$ROOT/android/mcrust.keystore"
KEYSTORE_PASSWORD="${MCRUST_KEYSTORE_PASSWORD:-mcrust-local-dev}"
if [ ! -f "$KEYSTORE" ]; then
    echo "== generating local keystore (Jayson's builds only; scrub before sharing)"
    keytool -genkeypair -keystore "$KEYSTORE" -alias mcrust \
        -keyalg RSA -keysize 2048 -validity 10000 \
        -storepass "$KEYSTORE_PASSWORD" -keypass "$KEYSTORE_PASSWORD" \
        -dname "CN=McRust, O=McRust, C=PH"
fi

VERSION="$(sed -n 's/.*android:versionName="\([^"]*\)".*/\1/p' android/AndroidManifest.xml | head -1)"
OUT="$ROOT/McRust_${VERSION}.apk"
"$BUILD_TOOLS/apksigner" sign \
    --ks "$KEYSTORE" --ks-key-alias mcrust \
    --ks-pass "pass:$KEYSTORE_PASSWORD" --key-pass "pass:$KEYSTORE_PASSWORD" \
    --out "$OUT" "$BUILD/aligned.apk"

echo "== verify"
"$BUILD_TOOLS/apksigner" verify --verbose "$OUT"
"$BUILD_TOOLS/aapt2" dump badging "$OUT"
"$BUILD_TOOLS/aapt2" dump permissions "$OUT" || true
ls -l "$OUT"
echo "OK: $OUT"
