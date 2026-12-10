# 02 — Feature inventory of the desktop app (for the phone redesign)

> **NOTE** 2026-12-10. Built by reading the code of `src/ui/` (51.8k lines), `src/*.rs` platform modules, `README.md` (Features, Usage) and every string in `locales/en-US/*.ftl`. Four read-only passes split the UI (content pages; global chrome; overlays and feature screens; Settings). Claims that touch the redesign directly were checked again by hand: long-press support (egui 0.37 `Response::secondary_clicked` includes `LONG_TOUCHED`, `container_secondary_clicked` does not), the Now playing header, and the History/Uploads select path. Line numbers are from the working tree on that date. Paths are relative to the repo root; `M` = `src/ui/mod.rs`, `P` = `src/ui/pages.rs`, `S` = `src/ui/shell.rs`, `W` = `src/ui/widgets.rs`.

## TL;DR

- **Routing** is one enum, `Page` (M:82), plus five overlay flags on `App`: `np_open`/`np_tab` (Now playing), `settings_open` (Settings is a sheet, not a page), `queue_open`, `fullscreen`, and the mini player's `Layout` (src/ui/mini.rs:483). `App::go` (M:1610) and `nav_back` (M:1639) are the only navigation entry points. `App::ui` (M:2334-2693) lays out, in order: player bar (bottom panel, M:2483) → sidebar (left panel, M:2539) → queue (right panel or floating, M:2560) → central page (`pages::page`, P:21) → Settings sheet (M:2653) → Now playing overlay (M:2656) → dialogs, palette, toasts. **That function is the hook for a phone layout.**
- **Scale:** 11 `Page` variants (19 counting the 9 Library tabs), 18 Settings tabs with about 160 options, about 13 dialogs, 4 mini-player forms, Now playing with 5 tabs plus 2 video modes, 3 long menus (song 15 items, card 10, collection 8), and about 25 in-app keyboard shortcuts plus 6 system-wide ones.
- **A phone is far below every layout threshold.** An S25+ at 1080×2340 px and 450 dpi is about 384×832 egui points, half of `MIN_SIZE` 760×480 (src/main.rs:90). The narrow paths that exist (queue floats under 1000, Settings becomes a one-column list under 860, Now playing stacks when h ≥ 1.35 w, the player bar folds buttons) are the parts worth keeping. The rest assumes a sidebar beside the page.
- **Features a finger cannot reach today:**
  1. **Drag a row**: reorder a playlist or the queue, or drop a song on a sidebar playlist. Drag is turned off for fingers (src/ui/row_drag.rs:91-101).
  2. **Right-click menus that ignore long-press** (`W:1251` `right_click_menu`): the A-B loop menu on every seek bar, the Top result card menu (no ⋮ either), and the search-dropdown hit menus.
  3. **Now playing's Related, Comments and Full screen**, which only appear when the pointer comes near the ⋯ button (src/ui/nowplaying.rs:393-408). Lyrics and Up next also have player-bar buttons.
  4. **Multi-select in History and Uploads**, which has no Select pill, only Ctrl/Shift-click (P:1808-1843).
  5. **Hover-only controls**: card ▶, row ▶, the like heart on unrated rows, the queue row ×, the playlist-cover pencil, the compact volume popup, and the mini-player buttons.
  6. **Double-click** actions (reset lyric timing, sidebar double-click to play), **mouse wheel** actions (volume over covers, seek over bars; the mini card's lyrics-mode volume is wheel-only), and **file drop** to upload.
- **Platform integrations:** media keys/MPRIS/SMTC (souvlaki has an `empty` backend on Android), tray, notifications, keep-awake, autostart, updater, Discord, Stream Deck, global hotkeys and Recognize song (audio capture) are all no-ops or stubs on Android today. Last.fm, ListenBrainz, proxy, jam, downloads and AirPlay/Chromecast (mDNS) are plain network code and should carry over.

Legend used below. Every tag marks an input that needs a touch path:

| Tag | Input |
|---|---|
| **[H]** | hover-revealed or hover-only information |
| **[R]** | right-click (✓LP = also opens on long-press; ✗LP = mouse only) |
| **[D]** | double-click |
| **[K]** | keyboard |
| **[M]** | Ctrl/Shift modifiers |
| **[W]** | mouse wheel or touchpad scroll |
| **[G]** | mouse drag |
| **[F]** | file drop |
| **[T]** | already works by touch |

---

## 1. Where the redesign hooks in

### 1.1 Data structures

| What | Where | Notes |
|---|---|---|
| `Page` enum | M:82-97 | Home, Explore, `Mood(params)`, `Library(LibTab)`, `Search(q)`, `Album(id)`, `Playlist(id)`, `Artist(id)`, Settings, Transfer, Jam |
| `LibTab` enum and labels | M:100-136 | Playlists, Saved ("Songs"), Songs ("Liked songs"), Albums, Artists, Podcasts, History, Uploads, Downloads. `ALL` order M:118 |
| `NpTab` enum | M:139-146 | Lyrics, UpNext, Related, Comments, Art. Saved as `np_art` |
| `START_PAGES` (Open on, and palette pages) | M:152-164 | 11 entries. `start_page` falls back to Home when signed out (M:181) |
| `Action` enum, every user intent | M:239-342 | Applied after the UI pass. The phone UI can push the same actions |
| `Dialog` enum | M:359-381 | Dialogs drawn by `draw_dialog` (src/ui/dialogs.rs:84) |
| `Selection` (multi-select) | M:399-440 | Ctrl toggles, Shift picks a range, `active` is select mode |

### 1.2 Navigation

| What | Where | Notes |
|---|---|---|
| `go` | M:1610 | Closes Now playing. Settings only sets `settings_open`. Going to the page you are on refreshes it. Otherwise pushes onto `back` |
| `nav_back` | M:1639 | Leaves, in this order: full screen → Now playing → Settings → search "Show all" → page history. Maps directly to Android Back |
| `nav_forward` | M:1654 | |
| `refresh` | M:1664 | |
| Page dispatch `pages::page` | P:21-61 | Settings draws nothing here; it is a sheet |
| Overlay toggles | src/ui/actions.rs | `toggle_lyrics` :811, `toggle_queue` :840 (in Now playing, the queue is its Up next tab), `queue_shown` :836, `set_mini` :855, `set_fullscreen` :880 |
| Shortcuts | src/ui/actions.rs:661-807 | The Esc chain at :785-803 is the Back-button model |

### 1.3 The main layout function: `App::ui` (M:2334-2693)

1. **Mini player branches.** These return early:
   - video PiP (M:2415)
   - pill (M:2425)
   - strip or the blank switch frame (M:2431-2444)
2. **Player bar**: `egui::Panel::bottom("player")` with `exact_size(bar_height())` (M:2483-2507). It calls `shell::player_bar` (S:1871), or `shell::floating_bar` (S:1730) for themes with a floating bar (M:2632-2646).
3. **Sidebar**: `egui::Panel::left("nav")` (M:2539-2553).
   - Its width is `sidebar_w − (sidebar_w − rail_w) × collapse` (M:2536-2538).
   - It calls `shell::sidebar` (S:563).
   - The resize handle is at M:2555-2559.
4. **Queue**:
   - Under 1000 pt wide it floats as an `Area` over the page (M:2561-2575).
   - Otherwise it is `Panel::right("queue")` (M:2576-2589).
   - Both call `shell::queue_drawer` (S:2849).
5. **Central panel** (M:2591-2624): `shell::top_bar` (S:1100), then `pages::page`. A glass theme runs the page under the top bar and player bar using `page_insets`.
6. **Settings sheet**: `pages::settings_sheet` (P:2205), drawn above the player bar (M:2653).
7. **Now playing**: `nowplaying::overlay` (src/ui/nowplaying.rs:27), drawn while `np > 0` (M:2654-2656).
8. **On top of everything**: `draw_dialog`, `palette::show`, the hotkey capture dialog, the release-notes card and dialog, search suggestions, recognize inline, toast (M:2666-2673).
9. **Window chrome**: `titlebar::window_buttons` and `resize_edges` (M:2677-2678).

Input pre-processing is in `raw_input_hook` (M:2695-2736):
- mini-player swipe
- volume and seek by wheel
- smooth-wheel glide
- middle-click autoscroll
- `row_drag::note_pointer`, which tells a finger from a mouse (src/ui/row_drag.rs:117-129)

### 1.4 Sidebar collapse and widths

- The hamburger `sidebar_button` (S:322-356) toggles `app.sidebar_collapsed`. This is the same flag as Settings › General › Collapse sidebar (P:3728). It is saved as `sidebar_collapsed` (M:2832).
- `is_rail = sidebar_collapsed XOR theme.nav_item.rail` (S:527).
- `sidebar_collapse()` animates 0.28 s with smoothstep (S:532-536).
- `rail_w` ≥ 60 (S:521).
- Full width:
  - `SIDEBAR_W` 236 (S:437)
  - dragged width within `SIDEBAR_RANGE` 200-300 (S:445)
  - capped to `window − QUEUE_PAGE_MIN(480) − docked queue` (S:478-493)
  - saved in the data-dir file `sidebar_width`
- On macOS the toggle sits in the title row (S:316, M:2625-2630).

### 1.5 Existing narrow-window handling

| Where | Threshold | Effect |
|---|---|---|
| src/main.rs:89-90, :165 | `DEFAULT_SIZE` 1200×780, `MIN_SIZE` 760×480 | `with_min_inner_size`. A saved size below the minimum is reset (M:3114). On Android the window is the screen |
| M:2561 | width < 1000 | Queue floats over the page instead of docking |
| M:2578, S:2814 | `QUEUE_PAGE_MIN` 480 | Page room kept beside a docked queue |
| S:541 | row ≥ 620 | App name in the top bar (rail only) |
| S:1211-1213 | 120 / 240 min | Search box gives way before the account button |
| S:2110-2206, :2727-2809 | fold 0-6 | Player-bar folding, in this order: Play on → Mini → Lyrics → Shuffle/Repeat → Heart and ⋯ → Queue. Also tighter transport spacing, icon-only volume with a **hover** popup, time label hidden, dislike folded into the menu. Tests at S:3333 and S:3379 |
| P:2195, P:2205-2296 | `SETTINGS_NARROW` 860 | Settings fills the region, shows the category list with chevrons, then one category with a back chevron (`app.settings_page`, M:913). **Phone-ready already** |
| src/ui/nowplaying.rs:866-886 | h ≥ 1.35 w (1.3 back) | **Portrait layout**: cover stacked over the panel. A phone is about 2.2, so it always stacks |
| src/ui/nowplaying.rs:921, :653-660 | width ≥ 860 is "wide" | Not portrait and not wide becomes lyrics-only |
| src/ui/nowplaying.rs:1563 | > 900 | Video gets a side panel; otherwise the panel sits under the video at 45 % |
| P:527 | < 820 | Selection bar is icon-only (names only in **[H]** tooltips) |
| src/ui/transfer.rs:290, :1280 | > 820 | Two columns; the review screen's left list only shows when wide |
| P:1662 | ≥ 900 | Artist top songs in 2 columns |
| W:1871 | > 520 | "Wide" song row (album column) |
| src/ui/presence.rs:259 | ≥ 600 | Discord preview, wide |
| S:3161 | height < 200 | Toast placed for the mini strip |
| src/ui/mini.rs:421 | `too_small` vs `MIN_SIZE` | Returning from the mini player regrows the window |
| M:3101 | `YTM_SIZE=WxH` | Dev hook to open at any size, for testing narrow layouts |

---

## 2. Screens and pages

### 2.0 Shared page helpers (P)

- **`page`** (P:21-83)
  - A vertical ScrollArea per page; each search keeps its own scroll position **[T]**.
  - Home loads more when within 700 px of the bottom.
- **`placeholder`** (P:141-167)
  - Skeleton while loading.
  - On failure: "Couldn't load this page" and a **Try again** pill.
- **`offline`** (P:172-205): wifi-off icon, "You're offline" or "Can't connect", and two pills: **Try again** and **Downloads** (goes to Library › Downloads).
- **`play_pill`** (P:209): Play, or Pause on the active list.
- **Find box** (`ListFind::show`, src/ui/find.rs:180-231)
  - Hint "Find in this list", a "found of total" count, and an × to clear.
  - Only shown for lists of 12 songs or more.
  - **Ctrl+Shift+F** focuses it **[K]**.
- **Sort pill** (P:437)
  - Options per page (P:413-434):
    - Liked: Recently liked, Oldest first, Title, Artist, Album, Duration.
    - Other playlists: Custom order plus the four fields.
    - Saved and Uploads: Recently added.
    - History: Recently played.
    - Downloads: Newest first.
    - Grids: Recent, A–Z, Z–A.
    - Albums: no sort.
  - The choice is remembered per list (100 lists).
- **Saved sort pill** (P:461): your own playlist's server-side sort orders (`Action::SortPlaylist`). Shows "Sorting…" while busy.
- **Select pill** (P:487): Select / Done.
- **Selection bar** (P:510-588), floating at the bottom of album/playlist pages and Library Liked, Songs, History, Uploads, Downloads.
  - Label: "Select songs" or "Selected: N".
  - Buttons:
    - Add to playlist
    - Remove from playlist (own playlist only)
    - Like or Remove like (hold)
    - Add to queue
    - Download (not on Downloads)
    - Select all / Select none
    - ×
  - Under 820 pt the buttons are icons whose names are only tooltips **[H]**.
  - Esc closes it **[K]**.
- **`list`** (P:320-370), the virtualized song list:
  - A click plays the list from that row, or plays just what is shown when a find or sort is active.
  - Ctrl-click or Shift-click picks rows **[M]**.
  - Drag reorder on own playlists **[G]**.
  - Rows can be carried out to the sidebar or queue **[G]**.
- **Shelves**
  - `card_row` and `release_card_row` (P:237): header with ‹ › arrows and a horizontal row of cards.
  - `song_grid` (P:260): columns of song rows; a click starts that song's **radio**; the right arrow loads more.
- **Horizontal scroller** `h_scroll` (W:2273-2377)
  - Arrows page by whole pages of cards.
  - Shift+wheel or horizontal wheel scrolls it **[W]**.
  - Mouse drag with coasting **[G]**.
  - A finger locks to one axis **[T]** (W:2410).

### 2.1 Home (`home`, P:592-668)

- **Shows:**
  - Mood/filter **chips** (P:593-607; `Action::HomeChip`; a second click clears it).
  - Shelves in YouTube Music's order:
    - Listen again as a **speed dial**: two cards per column, with a **History** pill (P:699-721).
    - Quick picks as a `song_grid`; the right arrow loads more (P:645-664).
    - Your mixes and other card shelves (`cards_shelf`, P:682).
  - Shelf titles are translated by `home_label` (P:671).
  - Infinite scroll (P:67-82). Empty state "Nothing here yet".
- **Controls:**
  - Chips.
  - Per shelf: ‹ › arrows, optional strap avatar, and a **⋮ "Hide this section"** (W:2199-2211). Hidden sections come back from Settings › General › Hidden on Home.
  - Cards and rows (§4).
- **Desktop-only inputs:**
  - Shelf arrows are named only by tooltip **[H]**.
  - Shift+wheel and drag on shelves **[W][G]** (a finger swipe works **[T]**).

### 2.2 Explore (`explore`, P:731-747)

- **Shows:**
  - New releases ("New releases for you" when signed in).
  - Top songs (`song_grid`, 4 rows).
  - Charts.
  - Moods & genres grids (`mood_grid` P:804; buttons 48 pt tall, brighten on hover **[H]**).
- **Click:** a mood button goes to `Page::Mood`.

### 2.3 Mood (`mood`, P:844-865)

- Title from `browse_label` (P:750).
- Card shelves and song grids, without ⋮ Hide.

### 2.4 Search (`search`, P:874-1050; `search_all`, P:1082-1139)

- **Scope chips** (signed in only): YT Music / Library / Uploads (P:1162-1183). Clicking the current one refreshes.
- **Sections, in order:**
  - **Top result** card (P:1200-1243)
    - Round play button that lifts on hover **[H]**.
    - Click opens the item.
    - **Its menu only opens on right-click**, and there is no ⋮ **[R ✗LP]** (P:1227).
  - **Songs** (up to 4). Play pill (`PlayFound`) and Show all pill. A row click starts its **radio**.
  - **Artists** and **Albums** card rows.
  - **Videos** (10 rows; hidden with Settings › Hide videos in search).
  - **More songs**.
  - **Playlists**, **Community playlists**, **Podcasts**.
  - **Episodes** (up to 6; play individually).
- **"Show all" view:**
  - ‹ Back, title, and a Play pill (songs only).
  - Every row. Paginates automatically near the end (P:1143).
- **Empty states:** "No results", "No results in your library", "No results in your uploads".
- **Transfer pick mode:** `transfer::pick_banner` (src/ui/transfer.rs:1488). Every row picks a match instead of playing.
- **Not here:**
  - Search rows have **no multi-select**.
  - Rows can be carried to the sidebar **[G]**.
- Recent searches live in the top-bar dropdown (§3.2).

### 2.5 Album / Playlist ("collection", P:1257-1484)

- **Header:**
  - Optional immersive art background.
  - 232 pt cover:
    - On your own playlist, a **hover pencil** opens Edit playlist **[H]** (P:1313-1318).
    - On an album, a click previews the cover (the AlbumCover dialog; its tooltip is "Preview album cover" **[H]**).
    - Download veil while a download runs.
  - Kind label (ALBUM / PODCAST / PLAYLIST).
  - "Synced from Spotify" tag; its menu is the sync menu (§2.13).
  - Title, artist links, "N tracks • M min".
  - Description cut to 2 lines, with **More** opening the Description dialog.
- **Button row** (P:1377-1471):
  - Play/Pause.
  - **Resume**, for playlists left part-way. Where it resumes is only in the tooltip "Continue from {title}" **[H]**.
  - Shuffle.
  - Radio.
  - Select.
  - Save to / Remove from library (albums and other people's playlists).
  - Download state pill:
    - Download
    - "Downloading X of Y" with ×; the cancel name is in a tooltip **[H]**
    - Downloaded ✓ (detail in a tooltip **[H]**)
    - Stopping…
  - **⋮ More options** (P:1433-1462): Play next, Add to queue, Share, Show in folder, Keep downloaded (playlists), Edit, Collaborate, Delete (own playlist).
  - Sort pill (or saved sort pill) and find box.
- **List:**
  - Album rows are numbered.
  - On your own playlist, row menus add "Remove from playlist".
  - **Drag reorder** only on your own, fully loaded playlist in Custom order (P:1479) **[G]**.

### 2.6 Artist (`artist`, P:1555-1748)

- **Hero**: name, subscribers, monthly listeners.
- **Buttons**: Play/Pause, Shuffle, Radio, **Subscribe / Subscribed**.
- **Top songs**: 5 rows, or 8 in 2 columns at ≥ 900. A **Show all** pill opens the top-songs playlist. Rows can be carried out **[G]**.
- **Release shelves** (Albums & singles and others): the end of the arrows loads more. Under each shelf: **More releases**, Loading…, or Try again (its reason is in a tooltip **[H]**).
- **Videos**: only when there are no top songs.
- **From your library**: cards plus Play and Shuffle.
- **Featured on**, **Fans might also like**.
- **About**: 8 lines with More/Less.

### 2.7 Library (`library`, P:1765-1970)

**Tab chips** (P:1768-1782): Playlists, Songs, Liked songs, Albums, Artists, Podcasts (only with Show podcasts), History, Uploads, Downloads.
- Switching does not push onto `back`. Clicking the current chip refreshes.
- Signed out, every tab except Downloads shows "Sign in to see…" and **Sign in with Google**.

| Tab | Controls | Notes |
|---|---|---|
| Playlists | **New playlist** pill, sort, card grid; card menu has Pin / Unpin playlist; pinned first | P:1932-1968 |
| Albums / Artists / Podcasts | sort, card grid | |
| Songs (saved) / Liked songs | Play, Shuffle, Select, sort, find; `list` | P:1900-1931 |
| History | sort and find only. **No Play, Shuffle or Select pill.** Multi-select only via Ctrl/Shift-click **[M]** | P:1808-1817 |
| Uploads | **Upload music** (file picker, src/ui/account.rs:14), Shuffle, sort, find; hint "Or drop audio files anywhere on the window" (**[F]**, M:2178). **No Select pill** **[M]**. Rows get "Delete upload" | P:1818-1843 |
| Downloads | **Kept playlists** strip (`offline_playlists::draw`, src/ui/offline_playlists.rs:188-255): "All downloads" chip, kept-playlist rows, then Play and numbered rows ("File unavailable" when missing). Otherwise: Play, Shuffle, **Open folder**, Select, sort, find; **download run cards** with progress and × cancel (P:1523); offline note; `list` | P:1844-1898 |

### 2.8 Settings (sheet; §7 lists every option)

- Opened by:
  - the sidebar Settings item
  - the account button (goes to Account)
  - Ctrl+, **[K]**
  - the palette
  - `go(Page::Settings)`
- It is a modal sheet above the pages, ending above the player bar (P:2205-2283).
  - Clicking the scrim closes it.
  - Esc clears the search, then closes **[K]**.
  - Under 860 pt: category list → category page with a back chevron.
- **Header** (P:2284): "Settings › tab" breadcrumb, ×, and a **Restart to apply** pill (`restart_reasons`, P:2316). The pill's tooltip lists the reasons **[H]**.
- **Search box** (P:2543)
  - `/` focuses it **[K]**.
  - Filters every tab's rows by words; British and American spellings are merged.

### 2.9 Now playing (`nowplaying::overlay`, src/ui/nowplaying.rs:27)

**Open:**
- Click on empty space in the player bar, the cover, the title, or the chevron.
- **Swipe up on the bar** **[T]** (src/ui/bar_swipe.rs).
- **L** (Lyrics) or **Q** (Up next) **[K]**.
- Palette.

**Close:**
- Header chevron-down.
- Esc **[K]**.
- **Swipe down** **[T]** (:94-98).
- Back.

**Layout:** portrait (stacked), wide (cover beside the panel), or narrow (lyrics only); see §1.5. Theme layouts: Corner, LyricsOnly, CoverHero.

**Header** (:377-454):
- Close chevron.
- **⋯ options**.
- **Hover-revealed extras** (only when the pointer is near ⋯ or one has focus) **[H]**, at :393-408 and `header_extras` :460-516:
  - Full screen
  - Comments (with Show comments on)
  - Related
  - Up next
  - Lyrics (disabled when there are none)

  **Related, Comments and Full screen have no other pointer path**. Full screen also has F **[K]**.

**Song / Video switch** (:1505-1554): Song and Video chips. Shown when a music video exists, not in a jam, and the theme allows.

**⋯ options menu** (:2414-2451):
1. **Icons** (W:1428-1491): Like (**hold to unlike**), Dislike, Add to playlist, Copy link, Download or Show in folder. Each is named only by tooltip **[H]**.
2. **Lyric options** (Lyrics tab):
   - Lyrics source submenu (opens on hover or click) with a sync-type dot per source.
   - Translation switch ("Translation · {language}").
   - Romanization switch.
   - **Timing** ‹ −0.1 s, value, › +0.1 s. **Double-click the value to reset** **[D]** (:2527). The offset is per song.
3. **Video quality** rows (while a video shows).
4. **Sleep timer** submenu: Off, 15/30/45/60 min, End of song. Hidden in a jam. **This is its only home.**
5. Play next, Add/Remove queue, Start radio, Go to album, Go to artist, Song info, Delete upload.

**Cover column** (:1223-1502):
- Click toggles play; the glyph shows on hover **[H]**.
- **Wheel sets the volume** **[W]**.
- Artist links.
- Theme `cover_progress`: hover reveals a seek capsule (click to seek; wheel **[W]**; right-click A-B loop **[R ✗LP]**).
- Theme `cover_controls`: hover reveals prev/next **[H]**.
- "No lyrics" note.
- Animated covers (Apple Music clips).

**Full-screen cover player** (:1041-1200), only in full screen with art ≥ 280 pt. It shows on pointer movement and hides after 2.5 s **[H]**:
- Seek line (drag; tooltip **[H]**; wheel **[W]**; right-click loop **[R ✗LP]**).
- Times.
- Shuffle, Prev, Play, Next, Repeat.
- Vertical volume (drag, wheel).
- Mute.
- Theme `fullscreen_progress_px`: a full-width seek bar.

**Tabs panel** (`np_content`, :621-801):
- Lyrics.
- Up next (`shell::queue_list`, §3.4).
- Related (`related::panel`, src/ui/related.rs:67: song shelves and card shelves; Try again).
- Comments (§2.10).
- Art.

**Lyrics** (`lyrics_panel`, :2154; renderer src/ui/karaoke.rs `View::show` :1369):
- States: loading, none, synced, unsynced ("These lyrics aren't synced").
- **Tap a line to seek** **[T]**.
- **Right-click a line** for Copy line / Copy lyrics (karaoke.rs:1322 `context_popup`) **[R ✓LP]**. Plain lyrics use the same menu (:2356).
- Wheel scrolls **[W]**; touch drag with coasting **[T]** (karaoke.rs:1614).
- **Resume autoscroll** pill; autoscroll also comes back by itself after 25 s.
- Credits: "Written by", and Unison "submitted by" links.

**Video in the window** (`video_stage`, :1557-1642):
- Click toggles play.
- **Double-click** goes to video full screen **[D]**.
- **Hover-revealed** PiP and Full screen buttons **[H]**.
- Title and artist links. Line pill (theme). Panel beside or below.
- Ambient light and visualizer come from Settings.

**Video-only full screen** (`video_fullscreen`, :1717-1840). Controls show on movement and hide after 2.5 s **[H]**:
- Click toggles play. **Double-click** exits **[D]**.
- Seek line (wheel, right-click loop **[R ✗LP]**).
- Prev, Play, Next, Mute, volume slider, time (tap toggles remaining).
- Exit (Esc), PiP (Ctrl+M), **Fill/Fit** (also **Z** **[K]**), quality pill.

**Window** (desktop): the top 44 pt drags the window; double-click maximizes; in full screen, double-click or drag leaves full screen.

### 2.10 Comments (`comments::panel`, src/ui/comments.rs:347)

- States: loading, turned off, failed (Try again).
- Sort chips: **Top** / **Newest**.
- **Composer**
  - "Add a comment…", Cancel, Post. Enter does not post.
  - Signed out: "Sign in to comment" and a Sign in pill.
- **Comment row**: avatar, author, time, text (6 lines); like with count; creator heart; **Reply** (inline box, @mention prefilled); **Replies (N)** / Hide replies.
- **Show more comments / replies**.
- Only hover highlights; no other desktop-only input.

### 2.11 Listen together / Jam (`jam::page`, src/ui/jam.rs:839)

- **Lobby** (:860-924)
  - Intro.
  - "Your name" field (32 characters).
  - **Host a jam** → Start.
  - **Join a jam**: code field and **Join** (Enter joins **[K]**). Errors in red.
- **Room** (:926-1016)
  - Code card (40 pt letters); Connecting… / reconnecting.
  - **Copy link**, **Copy code**.
  - Host toggles: **Guests can add songs**, **Guests can control playback**.
  - Guest: a read-only "Following the host" row with what guests may do.
  - **End jam** (host) / **Leave** (guest).
  - **People**: list with host crown and listener count.
- **Queue order row** (host, in the queue; jam.rs:634-650)
  - **As added** / **By listener** chips; their descriptions are only in tooltips **[H]**.
  - **Shuffle once**.
- **Opened by:** the sidebar item, the palette, jam links (`ytm-rs://jam/CODE` or `https://grapedjuice.github.io/ytm-rs/jam/?c=CODE`, src/deeplink.rs:33-60), and the search box (a pasted jam link).
- **In a jam:** guest restrictions show as toasts (:781-829). Tempo, the Song/Video switch and the sleep timer are off.

### 2.12 Recognize song (`src/ui/recognize.rs`; engine `src/recognize/`)

- **Start or cancel:**
  - The headphones button in the search box (S:1324-1337).
  - The global hotkey.
  - The tray menu.
  - The palette.
- **Presentations:**
  - **Inline card** above the bar (:210-232).
  - **Pop-out window**, always on top (:175-207), when the app is in the tray or in mini mode.
- **States:** Waiting → Listening (with a meter) → Identifying → Found / Unsure / No match / Failed. Failure reasons: unsupported, headset, no device, nothing playing, device changed, offline, no answer, rate limited (:450-461).
- **Controls:**
  - **Play** and **Add to playlist** on Found.
  - Hover-revealed × (Cancel / Dismiss) **[H]**.
- An answer also opens a search for it.

### 2.13 Transfer from Spotify (`transfer::page`, src/ui/transfer.rs:186)

- **Entry:**
  - Settings › Connections › Import › Open.
  - Palette.
  - Sidebar progress card.
  - Synced tag.
- **Breadcrumb**: back to Settings.

**Setup** (:211-457):
- YouTube sign-in check.
- **Pick up where it stopped**: Discard / Resume.
- **Synced playlists** card:
  - Per row: status text and one action pill (Use this sign-in / Stop / Sign in to Spotify / Review).
  - **⋮** menu: Check now, Open the playlist, Remove songs removed on Spotify (checkbox), Stop syncing.
- **Step 1 "What to copy"**: library list with **checkboxes** (batch), or **paste a playlist link**.
- **Step 2 Spotify account**:
  - Sign in to Spotify, or a "Sign in with cookies" sp_dc paste box.
  - Change.
- **Step 3 destination**:
  - Add to your Liked Music, or Make a new playlist (with a name field).
  - **Keep in sync** switch.
- **Start transfer** / "Start N transfers", plus an estimate line.

**Running** (:898-1108):
- Title per stage.
- **Cancel**, Pause/Resume, or **Check tracks (N)**.
- Progress card with ETA, step trail.
- Stat tiles.
- **Filter chips**: All / Matched / Needs a look / Not found.
- Song list: tapping a match's cover plays it; the play overlay is **[H]**.

**Review** (:1220-1484):
- **Keep current picks for the rest**, **All songs**, progress.
- Left list only when wide (> 820).
- Per song:
  - Candidate radio rows (tap a thumbnail to play).
  - **Search YouTube Music** (goes to Search in pick mode).
  - **Skip this song**, **Previous**, and **Use selected** / **Keep current pick** / **Leave it out**.

**Done** (:1646-1815):
- Transfer another.
- Open Liked / Open playlist / Open part N.
- Stat tiles.
- **Not added (N)** list: **Copy list**, and a per-row **Search** button.

**Failed** (:1817): Start over, Try again.

**Elsewhere:**
- Sidebar card (src/ui/transfer.rs:1910): status and progress; click opens the page.
- Synced card (:1967).
- Toasts (`poll`, :1990).

### 2.14 Mini player (desktop window mode, `src/ui/mini.rs`)

`Layout` is Full / Mini / Blank (mini.rs:483). The form is picked in M:2415-2434.

- **Strip** (`strip`, :1287-1455; 400×112 points)
  - Background: drag moves the window **[G]**; **double-click** returns to the full window **[D]**.
  - Cover: **wheel** sets the volume **[W]**.
  - Title, artists.
  - **Hover-revealed** buttons: Close, Full window, Pin / keep on top **[H]**.
  - Like (hold to unlike), Dislike, Prev, Play, Next.
  - Volume icon (mute; **wheel** changes the volume; level only in a tooltip **[H][W]**).
  - Seek line (wheel **[W]**, right-click loop **[R ✗LP]**).
- **Pill** (`pill`, :1475-1630; experimental; OpenGL)
  - Collapsed: progress ring and title.
  - **Hover expands it** to Prev, Play, Next, Lyrics (mic), More (Windows), × **[H]**.
  - Lyrics mode shows the current line.
  - Double-click returns to the full window **[D]**.
- **Card** (Windows; `card_body`, :2073-2352)
  - Less, Full window, Pin, Lyrics.
  - **⋮ shown on hover only** **[H]**. It holds the action icons, an in-menu **playlist picker** with search, Go to album, Go to artist.
  - **Right-click** opens the same menu **[R ✗LP]** (:2485).
  - "Playing from" link.
  - Cover (tap toggles play; wheel sets volume).
  - Like, Dislike.
  - Seek (end time toggles remaining).
  - Shuffle, Prev, Play, Next, Repeat.
  - Mute, volume slider.
  - **Lyrics mode**: tap a line to seek; chrome auto-hides (not on touch); **volume is wheel-only** on the right edge **[W]** (:2211-2237).
- **Picture in picture** (`video_pip`, :2558-2653)
  - Video fills the window.
  - **Hover** fades in Prev, Play, Next, Close, Full window, Pin, and the seek line **[H]**.
  - Double-click returns to the full window **[D]**.
- **Swipe to a corner** (`src/ui/mini/swipe.rs`): a two-finger touchpad swipe snaps the window to a screen corner.
- **Entry:** Ctrl+M, the bar's Mini player button, the palette, PiP buttons, auto-mini when the window loses focus.
- **Exit:** Ctrl+M, Full window, double-click.

On Android the closest analogues are Android PiP for video, the media notification, and the in-app mini bar above the bottom navigation.

### 2.15 Command palette (`src/ui/palette.rs`)

- **Ctrl+K** **[K]**. 560 wide. Search box. ↑↓ and Enter; Esc or a backdrop click closes. Fuzzy ranking; the last 8 commands rank higher.
- **Entries** (:158-226):
  - **Pages**: START_PAGES, Listen together, Transfer, Settings, Now playing.
  - **Settings**: all 18 tabs, plus sections (Speed and effects, Lyrics timing, Lyrics sources, Content, Song ratings, Colors, Import, Window, System shortcuts, Network, Storage, Updates), which open Settings with the search filled in.
  - **Playlists**: every library playlist.
  - **Actions**:
    - Play/Pause, Next, Previous, Shuffle, Like/Remove like.
    - Lyrics, Full screen.
    - Repeat (next state).
    - Show/Hide queue.
    - Mini player.
    - Start/End/Leave jam.
    - Recognize song.
    - New playlist.
  - **Search for "…"** (a link opens directly).
- On a phone its pages are covered by the bottom navigation. **"Full screen" and "New playlist" from anywhere** are the entries that need another home.

### 2.16 Release notes (`src/ui/notes.rs`)

- **Dialog** (:268-358): "Update available / ready / What's new", markdown notes, GitHub link.
  - Buttons per case: Restart to update + Later; Download + Later; Close.
- **"Updated to X" card** (:361-427): up to 3 bullets, See all notes, Got it, ×.

---

## 3. Global chrome

### 3.1 Sidebar (`shell::sidebar`, S:563-932)

1. **Head:** hamburger collapse (S:594, `sidebar_button` S:322) and logo (goes Home).
2. **Nav:** **Home**, **Explore** (also lit on Mood pages), **Library**, **Listen together** ("Listening: N" in a jam). Clicking the current item refreshes it (tooltip "Refresh (F5)" **[H]**). On the rail, labels are only tooltips **[H]**.
3. Divider.
4. **Playlists:**
   - Signed out: "Sign in to see your playlists" and **Sign in**.
   - Heading "PLAYLISTS", with an optional **+ New playlist** (theme `playlists_plus`).
   - Loading spinner; after 20 s, "Couldn't load your playlists" and **Try again**.
   - **Rows**, pinned first: cover, title, subtitle, downloaded veil, kept-downloaded mark, pin badge; accent color while playing from it.
     - Click opens it.
     - **Double-click plays it** **[D]** (S:874-882).
     - **Hover play triangle on the cover** **[H]** (S:823-855).
     - **Right-click** opens the card menu (`resp.context_menu`) **[R ✓LP]**.
     - **Drop target** for dragged songs: your own `PL…` playlists add the song; Liked Music likes it **[G]** (S:797-836, :888-895).
5. **Bottom:**
   - **Settings**.
   - **Spotify transfer card**.
   - **Update card**: Restart to update, or Update available (opens the notes).
6. **Resize:** a 6 pt edge drag **[G]**; double-click resets the width **[D]** (S:971-1034).

### 3.2 Top bar (`shell::top_bar`, S:1100-1396)

- **Back**, **Forward**, **Refresh**. Refresh's name is a tooltip **[H]**.
- App name: only beside the rail, at ≥ 620 pt.
- **Search box** (S:1210-1381):
  - Placeholder "Search songs, albums, artists" (adds ", podcasts" when podcasts are on).
  - Option: centered search bar.
  - **Recognize song** headphones button.
  - × clear.
  - Ctrl+F focuses it **[K]**.
  - ↑↓ walk the suggestions **[K]**.
  - Enter searches **[K]**.
  - A pasted link turns into a **link row**; **Shift+Enter adds it to the queue** **[K][M]**.
- **Suggestions dropdown** (`suggestions`, S:1423-1579):
  - **Link row** (Play this song / Open album / playlist / artist / Listen together).
  - **Search-term rows**, including **recent searches** with a trash **Remove**.
  - **Hit rows** (songs, videos, artists, albums): a tap opens them; **right-click opens the card menu** **[R ✗LP]** (S:1678).
- **Account button** (S:1400): avatar, initial, or person icon. Goes to Settings › Account. There is no account menu.
- Loading spinner.
- With the app's own title bar, the account button sits in the window-button notch.

### 3.3 Player bar (`shell::player_bar`, S:1871-2665)

**Whole bar:**
- A click on empty space toggles Now playing.
- **Swipe up/down** opens or closes it **[T]** (src/ui/bar_swipe.rs).

**Seek line** (top edge by theme; S:1935-2099):
- Click or drag **[T]**.
- Knob on hover (or always, with the setting) **[H]**.
- Time tooltip **[H]**.
- **Wheel seeks 5 s a notch** **[W]**.
- **Right-click: A-B loop** (Start loop here, End loop here, Stop looping) **[R ✗LP]** (src/ui/ab_loop.rs:148-171, `right_click_menu`). Not for jam guests.

**Left to right:**
1. **Cover**: hover chevron **[H]**; click toggles Now playing.
2. **Title**: opens Now playing; full text in a tooltip **[H]**.
3. **Artist links**, **album link** (when it fits).
4. **Right-click on the song area** opens the full song menu **[R ✓LP]** (S:2398). Its own items include Remove from playlist when playing from your own playlist.
5. **Like** (hold to remove).
6. **Dislike** (setting).
7. **⋯ song options**. Some themes show the heart and ⋯ only on hover **[H]**.
8. **Shuffle**, **Previous** (restarts past 3 s), **Play/Pause** (spinner while buffering), **Next**, **Repeat** (Off → All → One).
9. **Time label**: tap toggles elapsed or remaining.
10. **Speed and effects** (only with the setting on; `tempo_button` S:1773): popup with Speed, Transpose, Reverb, room chips, Back to normal. Its tooltip lists the changes **[H]**.
11. **Play on** (output picker, `pages::play_on_menu` P:4506): System default and sound cards; "Find speakers on your network"; AirPlay and Chromecast speakers.
12. **Lyrics** (toggles the Lyrics tab), **Queue** ("Queue (Q)"), **Mini player** ("Mini player (Ctrl+M)"), **Now playing** chevron.
13. **Volume:**
    - Mute icon.
    - 90 pt slider (drag; **wheel** **[W]**; % shown on hover **[H]**).
    - Compact mode: icon only, and the slider **pops up on hover** **[H]**.

**Folding:** S:2110-2206 (see §1.5). Not in the bar at all: sleep timer (Now playing ⋯), full screen (Now playing header **[H]** or F).

### 3.4 Queue / Up next (`queue_drawer` S:2849; `queue_list` S:2956)

- **Header:** × close, **Clear queue** (undo), **Save queue to a playlist** (signed in), **Select / Done**, "UP NEXT".
- **List:**
  - Empty: "Nothing queued yet".
  - **Playing from {kind}** link.
  - **Autoplay similar songs** checkbox.
  - Jam order row (host).
  - Rows (`track_row`, W:1761):
    - "Added by X" or "Smart shuffle" label.
    - Tap jumps to the song; tapping the current one toggles play.
    - **Ctrl/Shift-click picks** **[M]**.
    - **Hover × removes the row** **[H]** (W:1979).
    - ⋯ or **right-click** opens the song menu with Remove from queue **[R ✓LP]**.
    - **Drag reorder** (mouse only) **[G]**.
    - Songs dropped from other lists are inserted **[G]**.
- **Pick bar** (S:3054): Add to playlist, Remove from queue, Select all / none, Done.
  - **Shift+↑/↓** extends the pick **[K][M]**; **Ctrl+A** selects all **[K]**; Esc **[K]**.
- **Width:** 300-720 points, default 340. Edge drag **[G]**; double-click resets **[D]**. Floats under 1000 pt.

### 3.5 Toasts and Undo (S:3142; src/ui/undo.rs)

- Centered at the bottom, with an **Undo** link (tooltip "Undo (Ctrl+Z)"; Ctrl+Z works **[K]**).
- **Hovering keeps it up** **[H]**.
- Undoable: remove from queue, clear queue, remove from playlist, remove likes, delete playlist. Nothing is sent to YouTube Music until the toast settles.

### 3.6 Window chrome (`src/ui/titlebar.rs`)

- 56 pt top strip that drags the window; double-click maximizes; touch double-tap variant (:484-508).
- Notch with Minimize / Maximize / Close, or classic square buttons.
- Resize edges.
- macOS traffic lights.
- **None of it applies on Android**, except that the 56 pt top inset should become the status-bar inset.

---

## 4. Shared widgets, menus and dialogs

### 4.1 Song row `track_row` (W:1761-2012)

- **Click** does what the caller decides: play the list, start a radio, pick, or jump in the queue.
- **Hover:** highlight; ▶ over the cover or number; pick outline **[H]**. Equalizer bars on the song playing.
- **Text:** title with an E badge; artist links; "• N plays" or "Added by"; download mark; album link on wide rows. Cut-off text is complete only in a tooltip **[H]**.
- **Rating slot** (signed in, with the setting):
  - Liked: heart, **hold to remove** (default 600 ms; ratings.rs:144).
  - Disliked: thumbs-down, tap to remove; row dimmed.
  - Unrated: heart **shown only on hover or focus** **[H]** (W:1947).
- **Right end:**
  - Duration; in the queue it becomes a **hover ×** **[H]**.
  - **⋮ Song options**: always visible, or only on hover with theme `hover_menu` **[H]**.
- **Right-click anywhere** opens the song menu (`Popup::context_menu`) **[R ✓LP]** (W:2010).
- **Select mode:** a round checkbox.

### 4.2 Card (W:951-1047)

- Art zooms on hover **[H]**.
- **▶ play button rises on hover** **[H]**. It stays shown on the active item. Behavior: toggle the active item; start a song's radio; play a collection.
- Click opens the item.
- Two-line title (tooltip when cut **[H]**), subtitle with artist links, kept-downloaded mark.
- **⋮** always visible.
- **Right-click anywhere** opens the same menu **[R ✗LP]**. The ⋮ covers touch.

### 4.3 Menus

**Card menu, non-song** (`card_menu_contents`, W:1105-1163):
- Play
- Shuffle play
- Play next (album or playlist)
- Add to queue (album or playlist)
- Open
- Save to / Remove from library (album, signed in)
- Pin / Unpin to Listen again
- Download (album or playlist)
- Show in folder
- Pin / Unpin playlist (Library grid and sidebar)
- Copy link

**Song menu** (`song_menu`, W:1364-1546):
1. Like / Remove like (hold)
2. Dislike
3. Add to playlist
4. Remove from playlist (own playlist row)
5. Save to / Remove from library
6. Pin / Unpin to Listen again
7. Copy link
8. Show in folder, **or** Delete from downloads folder, **or** Download
9. Play next (in the queue: move up next)
10. Add to queue / Remove from queue
11. Start radio
12. Go to album
13. Go to artist
14. Song info
15. Delete upload

**Compact icon row** (`song_action_icons`, W:1428): like, dislike, add to playlist, copy link, download or show in folder. Used by Now playing and the mini card. Names are only tooltips **[H]**.

**Shelf ⋮**: Hide this section.

**Collection ⋮**: see §2.5.

**Sync ⋮**: see §2.13.

**Lyric line menu**: see §2.9.

**A-B loop menu**: see §3.3.

### 4.4 Dialogs (`src/ui/dialogs.rs`; modal, about 440 wide; Esc or a backdrop click closes them **[K]**)

| Dialog | Fields and buttons | Line |
|---|---|---|
| Add to playlist | New playlist row, search, playlist rows with **tick boxes** (tick adds; untick removes with Undo), Done | :199-260 |
| New playlist | Name (Enter creates **[K]**), private note, Create, Cancel | :261-274 |
| Edit playlist | Picture: **Change picture** (file picker, src/ui/account.rs:28) / Remove; Name; Description; Visibility Private / Unlisted / Public; Save | :275-316 |
| Already in the playlist | Skip duplicates, Add anyway, Cancel | :317-333 |
| Collaborate | Collaborate toggle (asks before turning off), Allow new collaborators, **Copy invite link**, collaborator list, Done | :413-484 |
| Song info | duration, credits by role, Done | :638-675 |
| Description | full text, Done | :678-685 |
| Delete playlist? / Delete upload? / Clear cache? | Delete or Clear (red), Cancel | :104-144 |
| Album cover preview | tilted cover; **tilt follows the hovering pointer** **[H]**; Close | :867-1034 |
| Download confirmation (large collections) | Download (N), Cancel (cancelling Keep downloaded turns it off) | :799-828 |
| Backup stream prompt | Turn on and retry, Settings, Not now | :365-409 |
| Hotkey capture | "Press the new shortcut", Cancel, Clear | src/ui/hotkeys.rs:126 |
| Color picker | saturation/value square and hue bar (drag **[T]**), hex field | src/ui/colorpick.rs:13-75 |

---

## 5. Interactions that rely on desktop input

Every row needs a touch path in the phone design. "Other path" names what already reaches the same feature without that input.

| Input | What it does | Where | Other path today | Risk |
|---|---|---|---|---|
| **[G]** Drag a song row | Reorder own playlist | row_drag.rs:77-107, P:1479 | Saved sort orders only (no manual order) | **High** (finger drag turned off, row_drag.rs:93) |
| **[G]** | Reorder the queue | S:3008-3034 | "Play next" moves a song up only | **High** |
| **[G]** | Drop a song on a sidebar playlist / Liked | S:797-836 | Song menu › Add to playlist / Like | Low |
| **[G]** | Drop a song into the queue at a spot | S:3035 | Play next / Add to queue | Low |
| **[R ✗LP]** | A-B repeat (loop start/end/stop) | ab_loop.rs:148-171 (all seek bars) | None | **High** (README feature) |
| **[R ✗LP]** | Top result's menu | P:1227 | None (no ⋮) | **High** |
| **[R ✗LP]** | Search-dropdown hit menu | S:1678 | Open the item, then use its page | Medium |
| **[R ✗LP]** | Card menu | W:1036 | ⋮ on the card | Low |
| **[R ✗LP]** | Mini card menu | mini.rs:2485 | ⋮ (hover) | (mini player only) |
| **[R ✓LP]** | Song row / player-bar song / sidebar playlist / lyric line menus | W:2010, S:2398, S:826, karaoke.rs:1324 | ⋮ / ⋯ (lyrics: none) | Long-press works; needs to be discoverable |
| **[H]** | Now playing tabs **Related**, **Comments**, **Full screen** (also Lyrics, Up next) | nowplaying.rs:393-408 | Lyrics and Queue bar buttons, L and Q keys, F key | **High** |
| **[H]** | Card ▶ quick play / row ▶ | W:986-1016, :1836, :1861 | Open the card, then Play; tap the row | Medium |
| **[H]** | Like heart on unrated rows | W:1947 | Song menu › Like | Low |
| **[H]** | Queue row × remove | W:1979 | ⋯ › Remove from queue, or pick mode | Low |
| **[H]** | Own playlist cover pencil (Edit) | P:1313 | ⋮ › Edit | Low |
| **[H]** | Compact volume popup, volume % | S:2631-2654, :2712 | System volume keys on a phone | Low |
| **[H]** | Tooltips that hold the only text: Resume "Continue from…", download cancel/done, release Try-again reason, jam order descriptions, selection-bar icon names (< 820), rail labels, tempo summary, cut-off titles | P:1388, :1421, :1426, :1700; jam.rs:642; P:527; S:647; S:1778; W:235 | None | Medium (lost information) |
| **[H]** | Mini strip/pill/PiP buttons, recognize ×, full-screen cover player and video controls (show on movement) | mini.rs:1315, :1532, :2589; recognize.rs:359; nowplaying.rs:1041, :1747 | Tap to reveal on a phone | Medium |
| **[D]** | Play a sidebar playlist | S:874-882 | Cover ▶ **[H]** or open and Play | Low |
| **[D]** | Reset per-song lyric timing to 0 | nowplaying.rs:2527 | Press ‹ › back to 0 | Low |
| **[D]** | Video → video full screen; exit it | nowplaying.rs:1591, :1739 | Hover buttons **[H]**, F / Esc | Medium |
| **[D]** | Reset sidebar / queue width; EQ band reset; speed slider reset; About version copy | S:1025, :2838; P:4817; P:4754; P:4148 | Drag; Copy pill | Low |
| **[M]** | Multi-select in **History** and **Uploads** | P:1808-1843 | None (no Select pill) | **High** |
| **[M]** | Range select (Shift-click) anywhere | P:350, queue.rs:110 | Tap each in select mode; Select all | Low |
| **[K]** | Space, Ctrl/Shift arrows, N/P, L, Q, +, F/F11, Z, Esc, Ctrl+M, Ctrl+K, Ctrl+F, Ctrl+Shift+F, Ctrl+Z, F5 / Ctrl+R, Ctrl+Q, Ctrl ±/0 zoom, Alt+←/→, `/` in Settings, Shift+Enter (link to queue), Shift+↑↓ / Ctrl+A in pick mode | actions.rs:661-807, palette.rs:138, S:1354, find.rs:227, S:3062-3075, P:2543 | Mostly on-screen buttons. Keyboard-only: **Shift+Enter** (pasted link → queue); **zoom** (also Settings); **Ctrl+A** (Select all pill exists) | Medium (link to queue) |
| **[K]** Mouse buttons 4/5 | Back / forward | actions.rs:693-696 | Android Back | None |
| **[W]** | Volume over covers (Now playing, mini), seek over any bar, Shift+wheel over shelves | volume_wheel.rs, seek_wheel.rs, W:2327 | Sliders, drag, swipe | Low. **Exception: the mini card's lyrics-mode volume is wheel-only** (mini.rs:2211) |
| Middle click | Browser-style autoscroll | autoscroll.rs | Swipe | None |
| **[F]** | Upload by dropping audio files on the window | M:2178 | Upload music (file picker) | Medium (needs SAF picker or share target) |
| Two-finger swipe | Mini player to a screen corner | mini/swipe.rs | n/a on a phone | None |
| Window drag/resize/maximize, always on top | titlebar.rs, mini.rs | n/a | None |
| Press and hold (touch-friendly, but hard to discover) | Remove a like | ratings.rs:144-239 | Setting "Safe liked songs" off makes it a plain tap | Keep |
| **[T]** already works | Swipe the bar up/down; touch scroll of pages, lyrics (coasting) and shelves (axis lock); title-bar double-tap; mini card autohide off on touch | bar_swipe.rs, karaoke.rs:1614, W:2410, titlebar.rs:492, mini.rs:2086 | | |

---

## 6. Platform integrations and Android fit

| Integration | Code | Desktop behavior | Android today | Fit on Android |
|---|---|---|---|---|
| System media controls (SMTC / MPRIS / macOS Now Playing) + Windows taskbar thumb buttons | src/media.rs, `media/thumbbar`; events handled in src/ui/responses.rs:88-114 | Play, pause, next, previous, seek, shuffle, repeat, volume, raise, quit | souvlaki's `empty` backend (vendor/souvlaki/src/platform/empty); thumbbar is Windows only | **Needed**: MediaSession and a media notification (requirement P5) |
| Tray icon + menu (song, play/pause, next, prev, Recognize, Show/Hide, Quit) | src/tray.rs; src/ui/integrations.rs:459 | Close to tray; click to play/pause | Stub `android/stubs/tray.rs` (src/main.rs:62) | Replaced by the foreground-service notification |
| Global hotkeys (6 commands) | src/hotkeys.rs:18-82 (`global-hotkey`) | Shift+Alt+P/N/B/=/− | Not built in | Replaced by headset and Bluetooth media buttons via MediaSession |
| Song notifications | src/notify.rs (Windows, Linux) | Title, artist, cover when the song changes in the background | No-op | Covered by the media notification |
| Keep awake / screen on | src/awake.rs | No sleep while playing; screen on for video or by setting | No-op (`cfg(not(any(windows, macos, linux)))`) | Needed: foreground service, plus `FLAG_KEEP_SCREEN_ON` for video and the setting |
| Autostart (window / minimized / tray) | src/autostart.rs | Starts at sign-in | No-op | Not meaningful |
| Updater (GitHub releases, channels, notes) | src/update.rs, src/ui/notes.rs | Downloads and installs | Install methods not applicable | Drop, or link to the release APK; keep "What's new" |
| Deep links (`ytm-rs://jam/CODE`, jam https link, music.youtube.com / youtube.com links) and single-instance handoff | src/deeplink.rs, src/link.rs:17 | A second instance hands the link over | Not wired | **Useful**: intent filters for `ytm-rs://` and YouTube Music links; an "Open with / Share to ytm-rs" share target. The share target also covers file upload |
| Discord Rich Presence | src/discord.rs (IPC pipe) | Card, buttons, settings tab | No Discord IPC on Android | Not possible on Android: list in quality-debt, hide the tab |
| Last.fm / ListenBrainz scrobbling | src/lastfm.rs, src/listenbrainz.rs | HTTP; Last.fm sign-in in the browser | Plain HTTP | Works; Last.fm needs a browser intent |
| Stream Deck remote (WebSocket on 127.0.0.1) | src/remote.rs | Local plugin | Compiles | Not meaningful |
| AirPlay / Chromecast output | src/airplay.rs, src/chromecast.rs, `mdns-sd` | "Play on" speakers | Untested | Possible (needs multicast lock and local-network permission); Chromecast fits Android best |
| Recognize song (records what the device plays) | src/recognize/capture.rs (Windows/macOS cpal loopback, Linux) | Shazam lookup | `Problem::Unsupported` (capture.rs:150) | Needs AudioPlaybackCapture (MediaProjection, API 29+) or the microphone |
| Credential storage | src/vault.rs (keyring on Windows/macOS/Linux, else a file) | Credential Manager, Keychain, keyring | File fallback | Acceptable; Android Keystore later |
| Google / Spotify sign-in, Turnstile (wry webview in a child process) | src/login.rs, src/turnstile.rs, src/main.rs:117-140 | Temporary webview window | Child process not possible | Needs an Android WebView activity (requirement P6; already in quality-debt) |
| File pickers (upload, playlist picture, download folder) | src/ui/account.rs:14, :28; src/downloads.rs:396 (`rfd`) | System dialogs | Stub that always cancels (android/stubs/rfd.rs) | Needs the Storage Access Framework (already in quality-debt) |
| Open folder / Show in folder / Log files / Edit theme.conf | src/open.rs; P:2969, :4148 | Opens the file manager or editor | n/a | Replace with share intents or drop; list in quality-debt |
| Clipboard (Copy link, code, lyrics, version) | `ctx.copy_text` (M:2405, …) | System clipboard | **Unverified** on NativeActivity | Check on the emulator |
| App icon variants, Dock icon, window material, RTSS, renderer, Windows full screen | src/appicon.rs, src/dock_icon.rs, src/backdrop.rs, src/rtss.rs, src/renderer.rs, src/fullscreen.rs | Desktop window | n/a | Drop; full screen becomes immersive mode |
| macOS app menu (Settings…, Window, Quit) | src/macos.rs | | n/a | Drop |
| Proxy (system, custom HTTP/SOCKS5) | src/proxy.rs | | Compiles | Works; "System" means environment variables |
| Screen reader (accesskit) | Cargo.toml (desktop only) | | Off | Deferred (requirement P8) |

---

## 7. Every Settings option, grouped as in the app

**Structure:**
- `SettingsTab` enum is at P:1976.
- `groups()` (P:2043) makes four groups, each with its own tabs. The rows of each tab are drawn by `settings_tab` (P:2446-2496).
- Stored in eframe storage (M:2744-2900) unless the row says "file:".
- **ON/OFF** is the default.
- **D** marks a desktop-window concept that probably means nothing on Android.

### 7.1 Listening

**Playback** (`settings_playback` P:2703, `settings_tempo` P:4745)

| Option | Control | Default |
|---|---|---|
| Autoplay | toggle | ON |
| Pick up the queue from other devices | toggle | ON |
| Resume playback when the app opens | toggle | OFF |
| Shuffle only unplayed album tracks | toggle | OFF |
| Smart shuffle | toggle | OFF |
| Gapless playback | toggle (disabled while crossfade is on) | ON |
| Crossfade songs | toggle | OFF |
| ↳ Crossfade length | 1–12 s | 5 |
| ↳ Crossfade style | Linear / Smooth / Bass swap | Linear |
| ↳ Crossfade when skipping | toggle | OFF |
| Skip silence at the end | toggle | OFF |
| Keep the screen on while music plays | toggle | OFF |

**Speed and effects** section. Controls are disabled in a jam; values reset at launch.

| Option | Control | Default |
|---|---|---|
| Speed and effects | toggle (also shows the player-bar button) | OFF |
| Speed | 0.5–2.0×, step 0.05 (double-click resets **[D]**) | 1.0 |
| Keep the pitch | toggle | ON |
| Transpose | ±12 semitones | 0 |
| Reverb | 0–100 %, step 5 | 0 |
| Room size | Room / Hall / Big hall | Room |

**Sound** (P:2851)

| Option | Control | Default |
|---|---|---|
| Volume normalization | Off / Normal / Quiet (shows this song's dB change) | Normal |
| Logarithmic volume | toggle | ON |
| Volume step | 1 / 2 / 3 / 5 / 10 % | 5 |
| Fade when pausing | toggle | ON |
| High quality audio | toggle | ON |
| Headphone crossfeed | Off / Light / Medium / Strong (disabled with Mono) | Off |
| Mono audio | toggle | OFF |
| Balance | L100 – Center – R100, step 5 | Center |
| Play on | System default, sound cards, network speakers | System default |
| Find speakers on your network | toggle | OFF |

**Equalizer** (P:4700)

| Option | Control | Default |
|---|---|---|
| Equalizer | toggle | OFF |
| Preset | Flat, Bass boost, Treble boost, Vocal, Rock, Pop, Electronic, Acoustic, Classical, Late night; "Custom" when none matches | Flat |
| Bands | 10 vertical sliders, 31 Hz–16 kHz, ±12 dB in 0.5 dB steps (double-click resets **[D]**) | 0 |
| Prevent clipping | toggle | ON |

**Lyrics** (P:3078; data in src/ui/lyric_prefs.rs)

| Option | Control | Default |
|---|---|---|
| Romanization | toggle | ON |
| Translation | toggle | ON |
| Translate into | language list | en |
| Lyrics style | Theme default, or any of 30 themes | Theme default |
| Text size | 60–180 % | 100 % |
| Line weight | Theme default / Light / Regular / Medium / Semibold / Bold / Extra bold | Theme default |
| Translation size | 60–200 % | 100 % |
| Quick line changes | toggle | OFF |
| Lyrics at the screen's refresh rate | toggle | OFF |
| *Lyrics timing:* Timing offset | ± 0.1 s stepper | 0 |
| *Lyrics timing:* Word-synced trim | ± 0.1 s stepper | 0 |
| *Lyrics timing:* Line-synced trim | ± 0.1 s stepper | 0 |
| *Lyrics sources* | ordered list of 17 providers (src/lyrics.rs:79), each with an on/off toggle and ↑/↓ buttons | all on except NetEase |

**Music videos** (P:2918)

| Option | Control | Default |
|---|---|---|
| Play songs, not music videos | toggle | ON |
| Show music videos | toggle | OFF |
| Video quality | 1080p / 720p / 480p / 360p | 720p |
| Ambient light | toggle | ON |
| Animated covers | toggle | OFF |
| Hide videos in search | toggle | OFF |
| Skip non-music parts (SponsorBlock) | toggle | OFF |

**Content & ratings** (P:2788)

| Option | Control | Default |
|---|---|---|
| Hide explicit songs | toggle | OFF |
| Show podcasts | toggle | OFF |
| Show comments | toggle | OFF |
| Use YouTube's Restricted Mode | toggle (needs Hide explicit) | OFF |
| *Song ratings:* Dislike button in the player | toggle | ON |
| *Song ratings:* Rating icons in song lists | toggle | ON |
| *Song ratings:* Dim disliked songs | toggle | ON |
| *Song ratings:* Dislike skips to the next track | toggle | OFF |
| *Song ratings:* Dislike notifications | toggle | ON |
| *Song ratings:* Like removal notifications (Undo) | toggle | ON |
| *Song ratings:* Safe liked songs (hold to unlike) | toggle | ON |
| *Song ratings:* Hold to remove like | 200–3000 ms, step 50 | 600 |

### 7.2 Look

**Themes** (P:3283)

| Option | Control | Default |
|---|---|---|
| *Colors:* Mode | System / Light / Dark | System |
| *Colors:* Accent color | Theme / System (Windows only) / From file (`theme.conf`, with Edit file **D**) / Custom (color picker) | Theme |
| *Colors:* Accent-colored controls | toggle | OFF |
| *Themes* | grid of 30 theme cards (assets/themes/presets) | ytm-rs |

**Appearance** (P:3392)

| Option | Control | Default |
|---|---|---|
| Always show the seek knob | toggle | OFF |
| Centered search bar | toggle | OFF |
| Window material **D** | None / Mica / Mica Alt / Acrylic (Windows 11, OpenGL, restart) | None |
| Animated background | toggle | ON |
| Background speed | 25–300 % | 100 % |
| Background brightness | 50–200 % | 100 % |
| Flat background | toggle, plus a color | OFF |
| Frosted glass | toggle | ON |
| Classic title bar **D** | toggle (app's own title bar only) | OFF |
| Pulse with the music | toggle | ON |
| Visualizer | toggle | OFF |
| Dim bright covers | toggle | ON |
| Font | Theme's font, 5 bundled fonts, installed fonts (installed list **D**) | Theme's font |
| Zoom **D** (becomes UI scale on a phone) | 75–200 % (also Ctrl ±/0) | 100 % |
| Animation speed | 100–400 %, or Off | 100 % |
| Smooth scrolling **D** | toggle | ON |
| Rubber band scrolling **D** | toggle (macOS only) | ON |

**Mini player** (P:3789). The whole tab is **D**.

| Option | Control | Default |
|---|---|---|
| Switch to mini player when unfocused | toggle | OFF |
| Pill mini player | toggle (OpenGL, restart) | OFF |
| Auto-hide controls | toggle | ON |
| Keep the pill extended in lyrics mode | toggle | OFF |
| Cover art background | toggle | ON |
| ↳ Cover blur index | 0–10 | 3 |
| ↳ Cover opacity | 0–100 % | 69 |
| Pill opacity | 10–100 % | 100 |
| Keep on top | toggle | ON |
| Swipe to a corner | toggle | OFF |
| Keep on top on Wayland | toggle (Linux) | OFF |

**App icon** (P:3890) **D**: 10 icons (Classic, YT Music, Smile ring, Rust gear, Waveform, Record, Lit line, Duet, Warp, Fluent), taskbar and tray preview. Stored in file: `app_icon`. Android could map it to activity-alias.

### 7.3 Accounts

**Account** (P:2591)

| State | Rows |
|---|---|
| Signed in | Name and **Sign out**; **Channel** picker (only with more than one channel; not during a transfer) |
| Signed out | **Sign in with Google**; **Sign in with cookies**: paste box, Open in browser, Sign in (src/ui/account.rs:91) |

**Connections** (P:3911, src/ui/transfer.rs:1850)

| Option | Control |
|---|---|
| Stream Deck **D** | toggle (OFF) |
| Last.fm | Connect / Disconnect (browser authorization) |
| ListenBrainz | Connect / Disconnect; User token field and Server field while not connected |
| *Import:* Transfer from Spotify | Open |
| *Import:* Spotify account | Sign in / Sign out; sp_dc cookie paste |
| *Import:* Check synced playlists | Off / When the app starts / Every 6 hours |

**Discord** (src/ui/presence.rs:17) **D on Android**. A Reset link appears when anything differs from the defaults.

| Section | Option | Control | Default |
|---|---|---|---|
| Discord | Rich Presence | toggle | ON |
| | Show when paused | toggle | OFF |
| | Hide details | toggle | OFF |
| Preview | | mock profile card and member-list row | |
| Discord status | Status text | App name / Line 1 / Line 2 / both | Line 1 |
| | App name | text field, 128 characters max | |
| Discord card | Line 1 | Title / Artist / Album / None, plus a link toggle | Title |
| | Line 2 | same, plus a link toggle | Artist |
| | Album art | toggle, plus a link toggle | ON |
| | Badge | None / Artist's picture / App icon | None |
| | Line 3 | same choices | Album |
| | Time | toggle | ON |
| Discord buttons | Buttons | toggle | ON |
| | First button | None / Song / Artist / Album / Listen together | Song |
| | Second button | same choices | None |

### 7.4 App

**General** (P:3507-3735)

| Section | Option | Control | Default |
|---|---|---|---|
| Language | Language | System or 21 locales (restart) | System |
| Song info | Song info language | YouTube Music language list | |
| | Song info country | country list | |
| Sharing | Copy as YouTube links | toggle | OFF |
| Hidden on Home | each hidden shelf | **Show** pill | |
| Window | Open on | the 11 START_PAGES | Home |
| | Close to tray **D** | toggle | OFF |
| | Click the tray icon to play or pause **D** | toggle (not Linux) | OFF |
| | Open when you sign in **D** | Off / In a window / Minimized / In the tray | Off |
| | Song notifications | toggle (Windows/Linux; on Android the media notification) | OFF |
| | Collapse sidebar **D** | toggle | OFF |

**Downloads** (P:2966)

| Option | Control | Default |
|---|---|---|
| Download folder | Change (picker) and Open **D** | |
| Download liked songs | toggle | OFF |
| Put albums and playlists in their own folder | toggle | OFF |
| Lyrics in the file | Timed / Words only / None | Timed |
| File format | AAC (.m4a) / Opus (.opus) | AAC |
| When a song has no Opus | Save it as AAC / Skip it (Opus only) | Save it as AAC |

**Keyboard shortcuts** (P:2475; src/ui/hotkeys.rs) **D**, except a Bluetooth keyboard:
- Open settings (Ctrl+,).
- **System-wide shortcuts:**
  - Master toggle (ON).
  - Per command: Play/pause, Next, Previous, Volume up, Volume down, Recognize. Each row has Change (capture dialog), an on/off toggle and Reset.
- **Other in-app keyboard shortcuts**: a read-only list (§5).

**Advanced** (P:3739, :4217, :3056)

| Section | Option | Control | Default |
|---|---|---|---|
| Advanced | Title bar **D** | Automatic / App's / System (Linux, restart) | Automatic |
| | Draw with Vulkan/Metal **D** | toggle (restart) | OpenGL |
| | Disable RTSS overlay **D** | toggle (Windows, restart) | ON |
| Network | Backup stream when songs stop | toggle | OFF |
| | Proxy | Use system settings / No proxy / Custom (restart); system info row; Address with Save; Test connection | System |
| Storage | Cache | size, and **Clear cache** with confirmation | |

**About** (P:3984-4214)

| Section | Option | Notes |
|---|---|---|
| Updates **D** | Automatic updates | toggle, ON |
| | Update channel | Stable / Nightly |
| | Status | plus one of Check now / Download / Restart to update |
| | Another copy | Linux only |
| | What's new in {version} | collapsible |
| About | ytm-rs {version} | Copy (double-click also copies **[D]**) |
| | Log files | Open **D** |
| | Credits | read-only |
| Sign-off | | download count |

**Saved state with no Settings row** (keep it on a phone):
- `volume`, `repeat`
- `time_left`, `video_fill`
- `np_art`
- `queue_width`
- `list_sorts`
- `pinned_playlists`, `resume_points`, `playlist_left_at`
- `kept_downloaded`
- `jam_name`
- `mini_lyrics`
- `lyric_pins`, `lyric_song_offsets`
- `hidden_home_sections`
- `update_seen`

---

## 8. What was not covered

- **Widget internals not traced**: `theme_card` drawing; the exact `hl`/`gl` lists (src/locale.rs); the mini-player window state machine (mini.rs:620-800, :1015-1100); karaoke rendering internals.
- **No runtime check**: this inventory is from reading code only. Nothing was run on the emulator, so it does not show what the 384-point screen actually draws today.
- **Unverified**: whether egui's clipboard works on Android NativeActivity.
