# Quality debt (Android port)

## Open

| What | Where | Why not yet | Fix | Done when |
|---|---|---|---|---|
| Desktop layout on a phone: the sidebar takes half the width, content is cut off on the right (on the S25+ the playlist page pushes its title and Edit off screen), the status bar covers ☰, the player sits under the 3-button navigation bar | `src/ui/` | Phone layout is design work; needs an approved design first (docs/research/01, 02) | Phone layout per the approved design | Every screen checked on the S25+ |
| Turnstile (a lyrics source's bot check) still spawns a child webview process, which Android can't do: that source fails | `src/turnstile.rs` | Same pattern as sign-in; not asked for yet | A hidden WebView through the bridge | That lyrics source answers |
| File picker (one or several files) not exercised from the UI: upload and playlist cover need a signed-in account | `android/stubs/rfd.rs`, `MainActivity.java` | Folder picking was tested; files share the path except the copy. Signed in on the S25+, but Upload and Edit are off screen in the desktop layout | Try both once the phone layout is in | An upload and a cover change succeed |
| Default download folder is inside the app's private data, invisible to the person | `src/downloads.rs` default | Upstream default from `directories` | Default to `Music/ytm-rs` on shared storage | A downloaded song shows in another music app |
| Downloads into a picked shared folder not tried; Android 11+ lets apps write audio files there, but a non-audio temp file may be refused | `src/downloads.rs` | Needs a download run | Download one song to `Music` | File plays from Files app |
| "Open" (download folder) and other "open in system" actions go through `open.rs`, which runs desktop openers | `src/open.rs` | Not checked | `Intent.ACTION_VIEW` through the bridge | Folder/link opens |
| No screen reader support | `Cargo.toml` (accesskit is desktop only) | Deferred by the owner (§1.C) | Switch to GameActivity | TalkBack reads the Home screen |
| Logs go to a file, not logcat | `android/entry.rs` | Enough for now | `android_logger` | `adb logcat` shows ytm_rs lines |
| No app icon | `android/AndroidManifest.xml`, `android/build.sh` | Function first | `res/` with the icon | Icon in the launcher |
| Background logic runs every 500 ms even when paused | `vendor/eframe/src/native/glow_integration.rs` | Simple and reliable; cost not measured | Slow the tick while paused | Battery use measured over 1 h |
| The first tap after coming back to the app is ignored (Sign in needed two taps) | `vendor/eframe` resume path, not traced | Seen once on the S25+ | Trace the first touch after resume | One tap opens Sign in after Home → app |
| Eight dead-code warnings on Android (code only desktop uses) | `src/` | Upstream code; silencing it means more diff | `cfg` the items | `cargo ndk check` without warnings |

## Paid

| What | Fixed | How checked |
|---|---|---|
| No background playback | 2026-12-10: `PlaybackService` (foreground, mediaPlayback) and eframe running the app's logic without a window | S25+ emulator: song ran out with the app in the background and the next one started; pause/play/next/previous through `cmd media_session dispatch`. S25+: 30 s in the background still playing, songs advanced on their own |
| No notification / lock-screen controls | 2026-12-10: souvlaki Android backend → `MediaSession` + `MediaStyle` | Notification shade shows art, title, artist, progress; on the S25+ the owner tapped pause, play, next, previous in the shade and on the lock screen, each changed the session |
| Sign-in ran a child process | 2026-12-10: `LoginActivity` (WebView, cookies via `CookieManager`) | Google's sign-in page opens edge to edge; Back cancels |
| Sign-in not tried with a real account | 2026-12-10 | S25+: owner signed in; sidebar showed Liked Music and their playlists, Home turned personal |
| Release and arm64 builds not tried; debug APK 195 MB | 2026-12-10: `ABIS=arm64-v8a PROFILE=release android/build.sh` | Release APK 20.5 MB, installs and runs on the S25+ (Android 17) |
| File pickers always cancelled | 2026-12-10: Storage Access Framework through `MainActivity` | Settings › Downloads › Change picked `/storage/emulated/0/Music` |
