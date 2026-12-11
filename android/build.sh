#!/usr/bin/env bash
# Builds the Android app: target/android/ytm-rs.apk, signed with the debug key.
#   android/build.sh                          the emulator (x86_64), dev profile
#   ABIS="arm64-v8a" PROFILE=release android/build.sh   a phone
# Needs: a JDK (javac), rustup targets {x86_64,aarch64}-linux-android, cargo-ndk, the Android SDK
# (platform 35, build-tools 36) and NDK 28.
set -euo pipefail
ROOT=$(cd "$(dirname "$0")/.." && pwd)
: "${ANDROID_HOME:=$HOME/Android/Sdk}"
: "${ANDROID_NDK_HOME:=$(ls -d "$ANDROID_HOME"/ndk/* | sort -V | tail -1)}"
export ANDROID_HOME ANDROID_NDK_HOME
HOST=$(ls "$ANDROID_NDK_HOME/toolchains/llvm/prebuilt" | head -1)  # linux-x86_64 or darwin-x86_64
# bindgen (rquickjs) uses the NDK's own libclang.
export LIBCLANG_PATH=${LIBCLANG_PATH:-$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/$HOST/lib}
ABIS=${ABIS:-x86_64}
PROFILE=${PROFILE:-dev}
BT=$(ls -d "$ANDROID_HOME"/build-tools/* | sort -V | tail -1)
JAR=$ANDROID_HOME/platforms/android-35/android.jar
OUT=$ROOT/target/android
WORK=$OUT/work

# NativeActivity needs a cdylib, and the package has only a bin. Rather than split
# src/main.rs (every upstream change to its module list would conflict), build the same
# sources as a library from a shadow package: the manifest plus a [lib], beside links to
# everything else, so CARGO_MANIFEST_DIR still finds assets/ and locales/.
CRATE=$OUT/crate
rm -rf "$CRATE" "$WORK"
mkdir -p "$CRATE" "$WORK/lib"
for entry in "$ROOT"/*; do
    case $(basename "$entry") in Cargo.toml|Cargo.lock|target|temp) ;; *) ln -s "$entry" "$CRATE/" ;; esac
done
{ perl -pe 's/^\[package\]$/$&\nautobins = false/' "$ROOT/Cargo.toml"; printf '\n[lib]\nname = "ytm_rs"\npath = "src/main.rs"\ncrate-type = ["cdylib"]\n'; } > "$CRATE/Cargo.toml"
cp "$ROOT/Cargo.lock" "$CRATE/"

echo "== Rust ($PROFILE: $ABIS)"
targets=()
for abi in $ABIS; do targets+=(-t "$abi"); done
CARGO_TARGET_DIR=$ROOT/target cargo ndk "${targets[@]}" -P 26 -o "$WORK/lib" \
    build --locked --lib --profile "$PROFILE" --manifest-path "$CRATE/Cargo.toml"

# openh264 (music videos) is C++: ship the NDK's C++ runtime when it's linked shared.
for abi in $ABIS; do
    if "$ANDROID_NDK_HOME"/toolchains/llvm/prebuilt/$HOST/bin/llvm-readelf -d "$WORK/lib/$abi/libytm_rs.so" | grep -q libc++_shared.so; then
        case $abi in arm64-v8a) triple=aarch64-linux-android ;; x86_64) triple=x86_64-linux-android ;; esac
        cp "$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/$HOST/sysroot/usr/lib/$triple/libc++_shared.so" "$WORK/lib/$abi/"
    fi
done

echo "== APK"
DEBUG_FLAG=()
[ "$PROFILE" = dev ] && DEBUG_FLAG=(--debug-mode)
"$BT/aapt2" compile --dir "$ROOT/android/res" -o "$WORK/res.zip"
"$BT/aapt2" link -I "$JAR" --manifest "$ROOT/android/AndroidManifest.xml" -o "$WORK/base.apk" "$WORK/res.zip" "${DEBUG_FLAG[@]}"

echo "== Java"
mkdir -p "$WORK/classes"
javac --release 17 -Xlint:-options -classpath "$JAR" -d "$WORK/classes" $(find "$ROOT/android/java" -name '*.java')
"$BT/d8" --release --min-api 26 --lib "$JAR" --output "$WORK" $(find "$WORK/classes" -name '*.class')
(cd "$WORK" && zip -qr base.apk lib classes.dex)
"$BT/zipalign" -f -p 4 "$WORK/base.apk" "$WORK/aligned.apk"
KS=${KEYSTORE:-$HOME/.android/debug.keystore}
if [ ! -f "$KS" ]; then
    keytool -genkeypair -keystore "$KS" -storepass android -keypass android -alias androiddebugkey \
        -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=Android Debug,O=Android,C=US" >/dev/null
fi
"$BT/apksigner" sign --ks "$KS" --ks-pass "pass:${KS_PASS:-android}" --ks-key-alias "${KS_ALIAS:-androiddebugkey}" \
    --out "$OUT/ytm-rs.apk" "$WORK/aligned.apk"
echo "== $OUT/ytm-rs.apk"
