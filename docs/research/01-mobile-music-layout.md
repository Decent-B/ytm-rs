# 01 — How mobile music apps lay out a phone UI

> [!NOTE]
> Researched 2026-12-10. Sources: Jetpack Compose Material 3 token sources (androidx-main, read
> 2026-12-10), developer.android.com (edge-to-edge, accessibility), Spotify support and newsroom,
> TechCrunch / 9to5Google / Android Authority / GSMArena / SlashGear reports from 2021–2026, and
> Spotify Community threads. Spotify publishes no dp specs, so every Spotify dimension below is
> an estimate and marked as such. Material 3 numbers come from the Compose token files and are
> exact. Target phone: 1080×2340 px at 450 dpi = density 2.8125, so about **384×832 dp**.

## TL;DR

- **Four destinations or fewer in a bottom bar**: Spotify uses Home · Search · Your Library · Create
  (Library moved to 3rd slot, Create "+" added bottom right, 2024–2025). YouTube Music is down to
  Home · Search · Library (Nov 2026). Settings and the account never sit in the bottom bar: Spotify
  puts them behind the **avatar at top left** → side sheet → "Settings and privacy".
- **M3 navigation bar is now 64 dp** (Expressive "flexible" bar; the old 80 dp bar is the "tall"
  token). Icon 24 dp, pill indicator 56×32 dp, label LabelMedium 12 sp. Add the bottom system inset
  below it.
- **Mini player is docked directly above the bottom bar** ("just above the menu bar", Spotify
  support): a floating rounded card with art, title/artist, Connect device, save (+/✓), play/pause, a
  thin progress line along its bottom edge. Tap or swipe up → Now Playing; swipe left/right → next or
  previous track. Height is not published; about 56–64 dp is consistent with screenshots (estimate).
- **Now Playing is a full-screen page, top to bottom**: collapse chevron · context title · ⋮ menu →
  large square art → title/artist + save → scrubber with times → shuffle · prev · play · next · repeat
  → Connect (left) / share + queue (right) → scrollable cards below (lyrics, about the artist).
  Swipe down or the chevron dismisses it.
- **Everything else about a track goes in a bottom sheet** (long-press or ⋮): add to playlist, add to
  queue, go to album / artist, share, hide, radio, sleep timer (on Now Playing).
- **List screens use filter chips + sort + grid/list toggle** (Library), **a search field over a
  2-column category grid** (Search), **chips over vertical shelves of horizontal carousels** (Home).
- **Desktop-only features do not get screen space**: crossfade, gapless, equalizer and normalisation
  live in Settings → Playback; sleep timer lives in the Now Playing ⋮ menu and in the queue footer.
- **Touch targets ≥ 48×48 dp; draw edge to edge** and pad by the status-bar and navigation-bar insets
  (enforced for targetSdk 35 on Android 15+).

## 1. Global navigation

### Spotify (2025–2026, phone)

| Item | Detail | Source |
|---|---|---|
| Bottom bar items | Home · Search · Your Library · Create (+) | TechCrunch 2025-05-07: Library "relocated … to be the third option", "tap the Create button at the bottom right" |
| Create | Opens a sheet: playlist, collaborative playlist, Blend; Premium also AI Playlist, Jam. Can be hidden: Settings → Content and display → "+" toggle (community report) | TechCrunch 2025-05-07; Spotify Community "Get rid of Create button" (marked Implemented) |
| Free tier | Free users see a Premium tab (not verified in a primary source for 2026) | uncertain |
| Settings / account | Avatar at top left of Home and Library → side sheet with View profile, What's new, Recents (sometimes missing), Settings and privacy | Spotify support "Privacy and social controls"; TechPP 2025-03-11; SlashGear 2025-09-14 |
| Active state | Filled icon + white label for the active tab, outlined icon + grey label for others; no M3 pill indicator (observation, not documented) | uncertain |
| Bar background | Gradient from transparent to black behind the bar so content scrolls under it (observation) | uncertain |

Exact Spotify dp values are not published. On screenshots the bar looks close to M3's 64 dp bar plus
the gesture inset (estimate).

### YouTube Music (Android)

- Aug 2025: Search moved from top-right into the bottom bar, replacing Explore (Android Headlines
  2025-08). Nov 2026: Samples tab removed. Bar is now **Home · Search · Library**, plus Upgrade for
  free users (9to5Google 2026-11-17).
- Top-right of Home holds the avatar (account and settings), notifications/activity and, rolling out,
  the "Ask Music" Gemini icon.

### Apple Music (Android 7.0, Oct 2026)

- Floating, translucent bottom bar and a **separate floating mini player** above it (no longer docked
  into the bar); edge-to-edge status and navigation bars; Settings regrouped (9to5Google 2026-10-30).

### Material 3 navigation bar (exact, Compose tokens)

| Token | Value |
|---|---|
| `NavigationBarTokens.ContainerHeight` (flexible, current) | **64 dp** |
| `NavigationBarTokens.TallContainerHeight` (old baseline) | 80 dp |
| Icon size | 24 dp |
| Active indicator (vertical item) | 56×32 dp, full pill (`CornerFull`) |
| Icon–label gap | 4 dp |
| Label | LabelMedium, 12 sp / 16 sp line |
| Items | 3–5 destinations |

The bar draws behind the gesture navigation bar and pads its items by the bottom system-bar inset
(developer.android.com edge-to-edge).

## 2. Mini player

| Aspect | Spotify | Source |
|---|---|---|
| Position | Docked above the bottom bar, on every tab, hidden only on Now Playing | Spotify support "Now Playing view": "Find Now Playing just above the menu bar" |
| Shape | Floating card, rounded corners, small side margins, background tinted from album art | Beebom / Android Headlines 2021-07 (rolled out since) |
| Progress | Thin line along the **bottom** edge of the card (moved there from the top in 2021) | Beebom 2021-07-29 |
| Contents, left → right | Square art · title (1 line) over artist (1 line) · Connect device icon · save (+ / ✓) · play/pause | Spotify support lists play/pause; Connect and save from Android Authority 2026-03-01 (mentions Connect, Like, Queue, Shuffle as bar candidates); order is an observation |
| Gestures | Tap or swipe up → Now Playing; swipe left/right on the bar → next/previous track | Android Authority 2026-03-01 |
| Known pitfall | The horizontal swipe conflicts with the Android back gesture (edge swipe skipped a track) | Android Authority 2026-03-01 |
| Known pitfall | Taps just below the bar start the list item behind it | Spotify Community (Android, "Tapping in between certain regions") |
| Height | Not published. About 56–64 dp card, art about 40 dp, matches screenshots and M3 two-line list item (56–72 dp) | estimate |

YouTube Music's mini player follows the same pattern (art, title/artist, play/pause, next) docked above
the bar; details not re-verified for 2026.

Implication for gestures: keep the horizontal swipe zone inside the card, not at the screen edge, and
inset it by the system-gesture insets (`systemGestures()` left/right).

## 3. Now Playing (full screen)

Spotify Android, top to bottom (support article + Android Authority + Community, July 2025 screenshots):

1. **Header row**: collapse chevron (left) · two-line context ("Playing from playlist" / playlist name)
   centered · ⋮ more options (right). Android uses vertical dots (Spotify support).
2. **Art**: large square, full width minus side margins (about 24 dp, estimate). Swipe left/right on
   the art skips tracks. Optional Canvas looping video replaces the art for some tracks.
3. **Title + artist**, left aligned, with **Save (+ / ✓)** at the right end of the title row.
4. **Live lyric line** under the art (Jan 2026, server-side, can be turned off in ⋮) — GSMArena
   2026-01-31.
5. **Scrubber** with elapsed time (left) and remaining or total (right) under it.
6. **Transport row**: shuffle · previous · large play/pause (circle) · next · repeat. Repeat cycles
   off → context → one (Spotify support).
7. **Utility row**: Connect device (left) · share and queue (right). Queue moved bottom-right in 2019
   for one-hand reach (Android Police 2019-03-15).
8. **Below the fold** (scroll): lyrics card, "About the artist", credits, events/merch. In July 2025
   the controls sat about one third from the bottom and a lyrics / artist card always peeked below
   them; users complained (Spotify Community thread 7056766).
9. **Dismiss**: chevron, system back, or swipe down (Android swipe-down was long requested; now present,
   Android Authority 2026-03-01).

Comparisons:

- **YouTube Music** (9to5Google 2026-04-14/23, v9.14): Song/Video switch at top (icons), art, title
  (tap → Related), like/dislike capsule, Lyrics button, progress bar, controls; the **bottom half now
  shows the Up next queue** (split view), swipe up again for full-screen queue.
- **M3 slider** (Expressive): 16 dp track, 4×44 dp handle. A thin 4 dp line (LinearProgressIndicator)
  is the M3 equivalent of the mini-player progress line.

## 4. Queue, lyrics, context menu

- **Queue** (Spotify, redesigned Nov 2024 and May 2025): opened from the queue icon at the bottom right
  of Now Playing. Current track at the top with play/pause; queued tracks with art in the middle;
  then "next from <context>" / recommended tracks (Premium); footer with **Shuffle, Smart Shuffle,
  Repeat, Sleep timer**; skip buttons removed from the queue screen (TechCrunch 2025-05-07, Neowin,
  Android Authority 2024-11). Swipe left on a queued track removes it; swipe right on a list track
  adds it to the queue (Android Authority 2026-03-01). Drag handles reorder (observation).
- **Lyrics**: a card below Now Playing; tap expands to a full-screen, color-filled, auto-scrolling
  view with share; resizable text in full screen (GSMArena 2026-01-31).
- **Track context menu**: long-press a row or tap its ⋮ → **modal bottom sheet**. Header shows art,
  title, artist. Items reported: Add to playlist, Add to Liked Songs, Add to queue, Hide song, Remove
  from this playlist, Go to radio, Go to album, Go to artist, View credits, Share, Sleep timer (Now
  Playing only). Exact order varies by version and entry point (Spotify Community threads; not in an
  official list — order uncertain).
- **M3 bottom sheet** (exact tokens): top corners 28 dp (`CornerExtraLargeTop`), drag handle 32×4 dp;
  list rows 56 dp (one line) / 72 dp (two lines) / 88 dp (three lines); leading image 56 dp, avatar 40 dp.

## 5. Library

Spotify "Your Library" (newsroom 2021-04-29, refined since):

- Header: avatar (top left) · "Your Library" title · search icon · "+" (create).
- **Filter chips** row: Playlists · Artists · Albums · Podcasts & Shows · Downloaded (Downloaded is
  Premium). Selecting one hides the others behind an ✕ chip; some versions show sub-chips (e.g. "By
  you", "By Spotify"). Active chip green in one tested variant.
- **Sort** button (left) with Recents / Recently added / Alphabetical / Creator / Custom order; sort is
  remembered per filter (Spotify Community, Oct 2021, v8.6.64).
- **Grid / list toggle** (right of the sort row). Grid = large cover tiles, 2–3 columns.
- Pinned items at the top (up to 4 at launch). Liked Songs is a pinned row.
- Inside a playlist (May 2025): Add · Edit · Sort buttons at the top (TechCrunch 2025-05-07).

M3 filter chip: 32 dp tall, 8 dp corners, LabelLarge 14 sp, 18 dp icon; touch target still 48 dp.

## 6. Search

- Spotify merged Browse into Search: page title "Search", camera icon (top right), a full-width
  search field ("What do you want to listen to?"), then category tiles "Browse all" in a **2-column
  grid** of colored cards with tilted art (TechRadar; Spotify Community).
- Tapping the field opens a separate typing screen with **recent searches** (each removable,
  "Clear recent searches"), then live results with type chips (Top, Songs, Artists, Albums,
  Playlists…). Recent-search rows play the item rather than re-running the query (Community).
- YouTube Music moved Search into the bottom bar for thumb reach (2025).
- M3 search bar: 56 dp tall, full pill, 24 dp icons, BodyLarge 16 sp input.

## 7. Home

- Spotify: avatar (top left) + **filter chips** (Music / Podcasts & Shows feeds since Aug 2022;
  current set "All · Music · Podcasts", Audiobooks in some markets — exact set uncertain) in a sticky
  header; then a quick-access grid of 2×4 recent items (art + name tiles; observation), then
  vertical **shelves** — each a section header (TitleLarge-like, bold, about 22 sp) with optional
  "Show all", over a horizontal carousel of square covers (~140–150 dp, estimate) with one or two
  caption lines (TechCrunch 2022-08-09, 2023-03-08).
- YouTube Music Home: mood chips (Energize, Relax, Workout…) at top, then shelves ("Quick picks" as a
  paged column grid, "Listen again", mixes).
- M3 small top app bar: 64 dp.

## 8. Settings

Spotify Android (SlashGear 2025-09-14): avatar → Settings and privacy → one scrolling list of category
rows, each opening a sub-page:

1. Account · 2. Content and display · 3. Playback · 4. Privacy and social · 5. Notifications ·
6. Apps and devices · 7. Data-saving and offline · 8. Media quality · 9. Advertisements ·
10. About and support. Log out at the bottom.

Sub-pages are plain lists: section header + rows with title, one-line summary and a trailing switch
or chevron. Playback settings grey out while Spotify Connect plays on another device.

## 9. Touch targets, insets, type

- **Touch targets: at least 48×48 dp** (developer.android.com accessibility). M3 small icon button is
  a 40 dp container with 24 dp icon inside a 48 dp target.
- **Edge-to-edge**: enforced for apps targeting SDK 35 on Android 15+. Top app bar and bottom nav
  stretch behind the status bar and navigation bar; pad tappable content by `systemBars()` insets,
  add `displayCutout()` for lists, and keep swipeable views off `systemGestures()` edges
  (developer.android.com edge-to-edge). Inset sizes are device-specific and must be read at runtime;
  do not hard-code (a 3-button bar is classically 48 dp, the gesture bar is smaller — uncertain per
  device).
- **Contrast**: 4.5:1 for text under 18 sp (14 sp bold), 3:1 otherwise.
- **M3 type scale (phone)**: HeadlineSmall 24/32 · TitleLarge 22/28 · TitleMedium 16/24 ·
  TitleSmall 14/20 · BodyLarge 16/24 · BodyMedium 14/20 · BodySmall 12/16 · LabelLarge 14/20 ·
  LabelMedium 12/16 · LabelSmall 11/16 (sp size / line height).
- **M3 spacing tokens**: 4 · 8 · 12 · 16 · 24 · 32 dp; screen side margin 16 dp on compact width.
- **Shapes**: 8 (small) · 12 (medium) · 16 (large) · 28 (extra large) dp corners.

## 10. Desktop-only features on a phone

How Spotify places features that a desktop app shows as panels or toolbar buttons:

| Feature | Spotify mobile placement | Source |
|---|---|---|
| Sleep timer | Now Playing ⋮ menu; queue footer (May 2025); moon icon on podcast Now Playing | Spotify newsroom "sleep timer"; TechCrunch 2025-05-07 |
| Equalizer | Settings → Playback → Equalizer (presets + draggable band dots) | support.spotify.com/article/equalizer |
| Crossfade, gapless, automix, normalise volume | Settings → Playback (track transitions) | techpp 2025-01-22 |
| Audio quality, download quality | Settings → Media quality | SlashGear 2025-09-14 |
| Queue panel | Full-screen page from Now Playing (not a side panel) | TechCrunch 2025-05-07 |
| Now Playing side panel (desktop) / lyrics | Below-the-fold cards on Now Playing | Spotify newsroom 2023 desktop; GSMArena 2026-01-31 |
| Volume | System volume keys; no in-app slider on phone except Connect remote volume (observation) | uncertain |
| Keyboard shortcuts, mini-window | Dropped | — |

Rule implied: a desktop panel becomes either a full-screen page reached from Now Playing, a bottom
sheet, or a Settings sub-page; rarely used toggles go to Settings, session-scoped ones (sleep timer)
go to the ⋮ menu.

## Sources

- Compose M3 tokens: https://github.com/androidx/androidx/tree/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens
  (NavigationBarTokens, NavigationBarVerticalItemTokens, SheetBottomTokens, ListTokens,
  FilterChipTokens, SearchBarTokens, AppBarTokens, SliderTokens, TypeScaleTokens, ShapeTokens,
  MeasurementTokens, IconButtonSmallTokens, LinearProgressIndicatorTokens)
- M3 navigation bar: https://m3.material.io/components/navigation-bar/specs (JS-only page; numbers
  taken from tokens above)
- Edge-to-edge: https://developer.android.com/develop/ui/views/layout/edge-to-edge
- Accessibility / 48 dp: https://developer.android.com/guide/topics/ui/accessibility/apps
- M3 Expressive nav bar: https://9to5google.com/2025/05/14/material-3-expressive-navigation/
- Spotify Now Playing view: https://support.spotify.com/us/article/now-playing/
- Spotify equalizer: https://support.spotify.com/ag/article/equalizer/
- Spotify privacy/settings path: https://support.spotify.com/us/article/privacy-and-social-controls/
- Spotify May 2025 update (Library 3rd, Create, queue): https://techcrunch.com/2025/05/07/spotifys-latest-update-gives-users-more-control-over-their-listening-experience
- Spotify gestures: https://www.androidauthority.com/spotify-shortcuts-gestures-android-3644492/
- Spotify lyrics on Now Playing: https://m.gsmarena.com/spotify_update_puts_lyrics_right_in_your_now_playing_screen-news-71340.php
- Spotify queue Nov 2024: https://androidauthority.com/spotify-queue-update-fixes-problem-3499145
- Spotify queue May 2025: https://www.neowin.net/news/spotifys-ui-update-solves-an-old-issue-but-stirs-new-complaints/
- Spotify mini player redesign: https://beebom.com/spotify-tests-new-mini-player-android
- Spotify queue button bottom right: https://www.androidpolice.com/2019/03/15/spotify-makes-your-song-queue-more-accessible-with-new-now-playing-ui/
- Spotify Now Playing July 2025 layout: https://community.spotify.com/t5/Android/Android-app-now-playing-new-layout/m-p/7056766/highlight/true
- Spotify Create button: https://community.spotify.com/t5/Implemented-Ideas/Mobile-Get-rid-of-Create-button-on-mobile-navigation-bar/idi-p/6453037
- Spotify Your Library: https://newsroom.spotify.com/2021-04-29/listeners-can-explore-their-spotify-collections-faster-and-easier-with-a-new-your-library-2/
- Spotify Library filters/sort: https://community.spotify.com/t5/Your-Library/New-Your-Library-view-iOS-amp-Android/m-p/5196163
- Spotify Home feeds: https://techcrunch.com/2022/08/09/spotify-updates-home-screen-with-new-personalized-discovery-feeds-music-podcasts ,
  https://techcrunch.com/2023/03/08/spotify-revamps-its-app-with-tiktok-style-discovery-feeds-smart-shuffle-for-playlists-and-more
- Spotify Search/Browse merge: https://techradar.com/uk/news/spotify-cuts-the-fat-from-its-premium-app-with-streamlined-overhaul
- Spotify settings list: https://www.slashgear.com/1965140/how-to-open-spotify-settings-on-android
- Spotify side menu: https://techpp.com/2025/03/11/spotify-icons-meaning/
- Spotify settings tricks (crossfade): https://techpp.com/2025/01/22/spotify-settings-tricks/
- Spotify sleep timer: https://newsroom.spotify.com/tag/sleep-timer
- YouTube Music tabs: https://9to5google.com/2026/11/17/youtube-music-no-samples-tab/ ,
  https://www.androidheadlines.com/2025/08/youtube-music-redesign-brings-search-to-your-thumbs-reach.html
- YouTube Music Now Playing split view: https://9to5google.com/2026/04/14/youtube-music-split-now-playing-redesign/
- Apple Music 7.0 Android: https://9to5google.com/2026/10/30/apple-music-7-0-redesign/
