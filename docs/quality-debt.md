# Quality debt (Android port)

## Open

| What | Where | Why not yet | Fix | Done when |
|---|---|---|---|---|
| Phone layout not finished. Done and checked on the S25+: tabs, mini player, Now Playing (song, Up next, Lyrics), account sheet, menus as bottom sheets, Library, playlist page, select mode, Search, Home, Explore, artist, album, Settings (list, a category, rows that stack). Not yet: Listen together, Transfer, dialogs, NP Related and Comments, queue drag and swipe-to-remove | `src/ui/phone.rs`, `src/ui/pages.rs` | In progress | Per the approved canvas | Every screen checked on the S25+ |
| Turnstile (a lyrics source's bot check) still spawns a child webview process, which Android can't do: that source fails | `src/turnstile.rs` | Same pattern as sign-in; not asked for yet | A hidden WebView through the bridge | That lyrics source answers |
| File picker (one or several files) not exercised from the UI: upload and playlist cover need a signed-in account | `android/stubs/rfd.rs`, `MainActivity.java` | Folder picking was tested; files share the path except the copy. Signed in on the S25+, but Upload and Edit are off screen in the desktop layout | Try both once the phone layout is in | An upload and a cover change succeed |
| Default download folder is inside the app's private data, invisible to the person | `src/downloads.rs` default | Upstream default from `directories` | Default to `Music/ytm-rs` on shared storage | A downloaded song shows in another music app |
| Downloads into a picked shared folder not tried; Android 11+ lets apps write audio files there, but a non-audio temp file may be refused | `src/downloads.rs` | Needs a download run | Download one song to `Music` | File plays from Files app |
| "Open" (download folder) and other "open in system" actions go through `open.rs`, which runs desktop openers | `src/open.rs` | Not checked | `Intent.ACTION_VIEW` through the bridge | Folder/link opens |
| No screen reader support | `Cargo.toml` (accesskit is desktop only) | Deferred by the owner (§1.C) | Switch to GameActivity | TalkBack reads the Home screen |
| Logs go to a file, not logcat | `android/entry.rs` | Enough for now | `android_logger` | `adb logcat` shows ytm_rs lines |
| Background logic runs every 500 ms even when paused | `vendor/eframe/src/native/glow_integration.rs` | Simple and reliable; cost not measured | Slow the tick while paused | Battery use measured over 1 h |
| Eight dead-code warnings on Android (code only desktop uses) | `src/` | Upstream code; silencing it means more diff | `cfg` the items | `cargo ndk check` without warnings |

## Paid

| What | Fixed | How checked |
|---|---|---|
| No background playback | 2026-12-10: `PlaybackService` (foreground, mediaPlayback) and eframe running the app's logic without a window | S25+ emulator: song ran out with the app in the background and the next one started; pause/play/next/previous through `cmd media_session dispatch`. S25+: 30 s in the background still playing, songs advanced on their own |
| No notification / lock-screen controls | 2026-12-10: souvlaki Android backend → `MediaSession` + `MediaStyle` | Notification shade shows art, title, artist, progress; on the S25+ the owner tapped pause, play, next, previous in the shade and on the lock screen, each changed the session |
| Sign-in ran a child process | 2026-12-10: `LoginActivity` (WebView, cookies via `CookieManager`) | Google's sign-in page opens edge to edge; Back cancels |
| Sign-in not tried with a real account | 2026-12-10 | S25+: owner signed in; sidebar showed Liked Music and their playlists, Home turned personal |
| Release and arm64 builds not tried; debug APK 195 MB | 2026-12-10: `ABIS=arm64-v8a PROFILE=release android/build.sh` | Release APK 20.5 MB, installs and runs on the S25+ (Android 17) |
| The first swipe or tap after opening or coming back to the app did nothing | 2026-12-10: egui lets a finger drag a list only once it has seen a touch screen; `raw_input_hook` tells it from the first frame | S25+: first swipe after a fresh start scrolled, twice; first tap after Home → app switched tab |
| Changing the app icon not tried on Samsung's launcher (One UI) | 2026-12-11: no change needed | S25+ (One UI, Android 17): all 10 icons picked in turn; each time the app stayed open (one process throughout), the app list showed the new icon and it opened the app; also from cold; an update kept the chosen icon; Recents shows one task. The owner then put the icon on the home screen and switched icons: it followed |
| No app icon; Settings › App icon did nothing on Android | 2026-12-11: an adaptive icon per icon (`android/icons.py` → `android/res`), a launcher entry per icon (`activity-alias` → `Launcher` trampoline in its own task), `Bridge.setIcon` | Emulator: Classic on the launcher after install; picking Rust gear, then Duet, changed the home screen icon within 4 s, the app stayed open (same process and task), the new icon opened it, also from cold |
| File pickers always cancelled | 2026-12-10: Storage Access Framework through `MainActivity` | Settings › Downloads › Change picked `/storage/emulated/0/Music` |
