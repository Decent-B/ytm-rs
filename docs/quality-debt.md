# Quality debt (Android port)

## Open

| What | Where | Why not yet | Fix | Done when |
|---|---|---|---|---|
| Desktop layout on a phone: the sidebar takes half the width, content is cut off on the right, the top bar sits under the status bar | `src/ui/` | Phone layout is design work; needs an approved design first | Phone layout (collapsed sidebar or bottom navigation, safe-area insets) | Every screen checked on the S25+ emulator |
| No background playback: audio stops when Android kills the activity | `android/` | Needs Java: a foreground `MediaSessionService` | Java service + media notification, bridged through JNI | Plays with the screen off for 10 min |
| Sign in runs the webview as a child process, which Android can't do | `src/login.rs`, `src/turnstile.rs` | Untested; needs an Android `WebView` | Sign-in through a Java `WebView` activity | Signed-in library loads |
| File pickers (upload, profile picture, download folder) always cancel | `android/stubs/rfd.rs` | No Java yet | Storage Access Framework through JNI | Each picker returns a file |
| No screen reader support | `Cargo.toml` (accesskit is desktop only) | eframe has it on Android only with GameActivity | Switch to GameActivity | TalkBack reads the Home screen |
| Logs go to a file, not logcat | `android/entry.rs` | Enough for now | `android_logger` | `adb logcat` shows ytm_rs lines |
| No app icon; debug APK is 195 MB | `android/AndroidManifest.xml`, `android/build.sh` | First run only | Add `res/` with the icon; release build per ABI | Icon in the launcher; release APK size measured |
| Release and arm64 builds not tried; desktop build not re-checked after the `cfg` changes (this machine lacks GTK dev libraries) | `Cargo.toml`, `src/main.rs` | Not needed for the emulator run | Build both; desktop CI on the fork | Both build |
| Six dead-code warnings on Android (code only Linux/macOS/Windows use) | `src/` | Upstream code; silencing it means more diff | `cfg` the items, or upstream it | `cargo ndk check` without warnings |

## Paid

(none yet)
