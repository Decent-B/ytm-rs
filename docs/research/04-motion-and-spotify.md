# 04 — Spotify's public design guidance and iOS motion numbers

> [!NOTE]
> Researched 2026-12-11. **[official]** = the vendor's own page; **[community]** = widely cited,
> not published by the vendor; **[observed]** = seen in the app or reported by press;
> **[derived]** = our own maths from official values. Complements `01-mobile-music-layout.md`.

## A. Spotify (Encore)

- **[official] Encore publishes structure, not numbers.** Foundation = color, type, motion, spacing,
  writing, accessibility and tokens; local systems (Consumer Mobile, Web, …) build on it. No spacing,
  type scale, radii, row heights or touch targets are public.
  <https://www.designsystems.com/how-spotifys-design-system-goes-beyond-platforms/>,
  <https://engineering.atspotify.com/2023/05/multiple-layers-of-abstraction-in-design-systems>
- **[official] Developer design guidelines** (third-party apps): artwork corner radius **4 px** small/medium,
  **8 px** large; truncation budgets playlist/album 25 chars, artist 18, track 23 (full text must stay
  reachable); fallback background `#191414`. <https://developer.spotify.com/documentation/design>
- **[official] Overflow glyph: Android = "3 vertical dots", iOS = "3 horizontal dots".**
  <https://support.spotify.com/us/article/play-queue/>
- **[observed] Overflow placement:** trailing end of track rows; in the action row under the title on
  playlist/album headers (big Play at the far right of that row); top right of Now Playing.
- **[community] Small ⋮ targets get mis-tapped and start playback.**
  <https://community.spotify.com/t5/Android/Menu-button-next-to-track-SHOULD-NOT-START-PLAYING-IT/td-p/1316465>
- **[official] Gestures:** swipe right on a track adds it to the queue; swipe left in the queue removes it.
  <https://support.spotify.com/us/article/play-queue/>
- **[observed, Android Authority 2026-03-01]** mini player: swipe left/right skips, swipe up/down shows/hides
  Now Playing; long-press a track opens its menu.
  <https://www.androidauthority.com/spotify-shortcuts-gestures-android-3644492/>
- **[official]** Motion principles exist ("expressive, fluid, easy to use") but no durations or curves are
  published. <https://spotify.design/article/bringing-the-spotify-heart-to-life>

## B. iOS motion

### Springs [official]

| API | Values |
|---|---|
| `spring(duration:bounce:)` | defaults 0.5 s, bounce 0 (critically damped) |
| `.smooth` / `.snappy` / `.bouncy` | 0.5 s, bounce 0 / 0.15 / 0.3 |
| `Animation.default` (iOS 17+) | response 0.55, dampingFraction 1.0 |
| `.interactiveSpring` | response 0.15, dampingFraction 0.86 (for driving gestures) |
| `UISpringTimingParameters()` | damping ratio 4.56 (overdamped) |

Sources: <https://developer.apple.com/documentation/swiftui/animation>,
<https://developer.apple.com/documentation/swiftui/spring>, WWDC23 "Animate with springs"
<https://developer.apple.com/videos/play/wwdc2023/10158/> (bounce 0 is the most versatile; be cautious
above about 0.4).

Conversion to a mass–spring integrator (WWDC23, checked against `Spring` docs), mass 1:
`k = (2π/T)²`, `c = 4π(1−b)/T` for bounce `b ≥ 0`. `T = 0.5, b = 0` → `k = 157.9, c = 25.1`.

### Gestures [official, WWDC18 "Designing Fluid Interfaces"]

<https://developer.apple.com/videos/play/wwdc2018/803/>

- Content stays attached to the finger 1:1; every animation is interruptible (touch-down grabs it where it is).
- Release velocity comes from the touch history and is handed to the spring as its initial velocity.
- Pick the destination from the **projected** end position, not the current one.
- Music's Now Playing: tap-to-present 100% damping; swipe-to-dismiss 80% damping (bounce ≈ 0.2).
- Drag hysteresis "usually 10 points".

### Scrolling [community]

- Deceleration rate `.normal` = 0.998 per ms (`.fast` 0.99); projection
  `project(v) = (v/1000)·r/(1−r)` ≈ `0.5 s × v` for `.normal`.
  <https://medium.com/ios-os-x-development/gestures-in-fluid-interfaces-on-intent-and-projection-36d158db7395>
- Rubber band `f(x) = (1 − 1/(x·c/d + 1))·d`, `c = 0.55`. egui 0.37's `ScrollArea` already uses this slope
  and a critically damped spring back (`egui/src/containers/scroll_physics.rs`).

### Sheets [official, HIG]

Support swipe to dismiss, show a grabber, detents large and medium.
<https://developer.apple.com/design/human-interface-guidelines/sheets>. No official dismiss threshold or
duration; **[derived]** dismiss when `offset + project(v) > ½ height`, else spring back with bounce 0.

## What we apply

1. One spring everywhere: `T = 0.5 s`, bounce 0; 0.2 only when a flick dismisses. Retargets keep velocity.
2. Sheets (Now Playing, menus, account) follow the finger and settle by projected position.
3. 10 dp slop before a drag locks to an axis.
4. ⋮ is vertical, at the trailing end, with a 48 dp hit area.
5. Mini player: swipe up opens, left/right skips. Track rows: swipe right queues; queue: swipe left removes.
6. Artwork radius 4 dp on rows and cards, 8 dp on the large art.
