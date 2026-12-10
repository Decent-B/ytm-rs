# ytm-rs on Android

The desktop app, unchanged, built as a library that `NativeActivity` loads. What's
Android's own lives here; shared code only gains `cfg` lines:

- `entry.rs`: `android_main`, which points the desktop code's environment hooks
  (`YTM_DATA_DIR`, `HOME`, `TMPDIR`, `YTM_LOG`, `SSL_CERT_FILE`) at the app's folders and runs `main`.
- `bridge.rs` + `java/`: the Java side (framework APIs only, no AndroidX):
  `PlaybackService` (background playback, MediaSession notification), `LoginActivity`
  (sign-in in a WebView), `MainActivity` (NativeActivity plus the system file picker).
- `stubs/`: what stands in for desktop-only crates (`rfd` → the system picker, the tray).
- `build.sh`: the APK, without Gradle.

Outside this folder: `vendor/eframe` runs the app's logic while Android has taken the
window away (the app in the background), and `vendor/souvlaki` has an Android backend
that hands media updates to `bridge.rs`.

## Build and run on the emulator

Needs a JDK, `rustup target add x86_64-linux-android aarch64-linux-android`, `cargo install cargo-ndk`,
and the Android SDK with platform 35, build-tools and NDK 28.

```bash
android/build.sh                                   # target/android/ytm-rs.apk (x86_64, dev)
adb install -r target/android/ytm-rs.apk
adb shell am start -n dev.binhnguyen.ytmrs/.MainActivity
adb shell run-as dev.binhnguyen.ytmrs cat files/ytm-rs.log
ABIS=arm64-v8a PROFILE=release android/build.sh    # a phone
```

The emulator profile matching a Galaxy S25+ at its default FHD+ resolution:
`s25plus_api36`, 1080×2340 at 450 dpi, Android 36 x86_64.

## Run on a phone from WSL

Under WSL the phone's USB stays with Windows, so start Windows' adb server on a second port
and point the WSL tools at it; `scrcpy` (Linux build, through WSLg) mirrors the screen.

```bash
adb.exe -P 5038 start-server                       # Windows' adb from its SDK
export ANDROID_ADB_SERVER_PORT=5038
ABIS=arm64-v8a PROFILE=release android/build.sh
adb install -r --user 0 target/android/ytm-rs.apk  # --user 0: Samsung's Secure Folder is another user
ADB=$(which adb) scrcpy --no-audio --stay-awake
```
