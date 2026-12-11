//! Android: the phone's frame, in place of the desktop window's sidebar, top bar and player
//! bar. A top row for the page, the page itself, then a mini player over four tabs, and the
//! account sheet the avatar opens (docs/research/01-mobile-music-layout.md, the approved canvas).
//! The pages are the desktop's.

use egui::{Align2, Color32, Rect, Sense, Ui, UiBuilder, pos2, vec2};

use super::pull::{Feed, Pull, Slide, SlideFeed};
use super::widgets::{self, icon_at, named, paint_cover, text_at};
use super::{Action, App, LibTab, Page, shell};
use crate::theme::{self, icon};

/// Material 3's navigation bar, and the mini player over it with a gap of 4.
const TABS_H: f32 = 64.0;
const MINI_H: f32 = 56.0;
const MINI_GAP: f32 = 4.0;
/// The top row: the avatar, the search box, or Back.
const TOP_H: f32 = 56.0;
/// Margin at the screen's sides.
const SIDE: f32 = 16.0;

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Home,
    Explore,
    Search,
    Library,
}

impl Tab {
    const ALL: [Self; 4] = [Self::Home, Self::Explore, Self::Search, Self::Library];

    fn of(page: &Page) -> Option<Self> {
        match page {
            Page::Home => Some(Self::Home),
            Page::Explore | Page::Mood(_) => Some(Self::Explore),
            Page::Search(_) => Some(Self::Search),
            Page::Library(_) => Some(Self::Library),
            _ => None,
        }
    }

    fn glyph(self) -> char {
        match self {
            Self::Home => icon::HOUSE,
            Self::Explore => icon::COMPASS,
            Self::Search => icon::SEARCH,
            Self::Library => icon::LIBRARY,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Home => crate::tr!("settings-home"),
            Self::Explore => crate::tr!("nav-explore"),
            Self::Search => crate::tr!("settings-search"),
            Self::Library => crate::tr!("nav-library"),
        }
    }
}

/// The tab a page belongs to: its own, or for an album, artist or playlist, the one it was opened from.
fn tab(ctx: &egui::Context, page: &Page) -> Tab {
    let id = egui::Id::unique("phone-tab");
    match Tab::of(page) {
        Some(t) => {
            ctx.data_mut(|d| d.insert_temp(id, t as u8));
            t
        }
        None => ctx.data(|d| d.get_temp::<u8>(id)).and_then(|i| Tab::ALL.get(i as usize).copied()).unwrap_or(Tab::Home),
    }
}

/// How tall the mini player and the tabs are together, the system's navigation bar not counted.
pub(super) fn dock_h(app: &App) -> f32 {
    if docked_away(app) {
        return 0.0;
    }
    TABS_H + if app.current().is_some() { MINI_H + MINI_GAP } else { 0.0 }
}

/// The keyboard covers the dock, as it does in other apps, and Settings, a screen of its own.
fn docked_away(app: &App) -> bool {
    crate::android::bridge::keyboard_up() || app.settings_open
}

fn account_id() -> egui::Id {
    egui::Id::unique("phone-account")
}

/// The whole frame, over the background already drawn.
pub(super) fn frame(app: &mut App, ui: &mut Ui, now: f64) {
    crate::android::bridge::vote_frame_rate();
    let ctx = ui.ctx().clone();
    let screen = ctx.content_rect();
    let full = ctx.viewport_rect();
    let page = app.page.clone();
    let tab = tab(&ctx, &page);
    // The keyboard covers the dock, as it does in other apps: the page ends on the keyboard.
    let keyboard = crate::android::bridge::keyboard_up();
    let bottom = if keyboard { screen.bottom() } else { full.bottom() };
    let dock_top = screen.bottom() - dock_h(app);

    let top = Rect::from_min_size(screen.min, vec2(screen.width(), TOP_H));
    // Scrolled, the top row gets the page's colour behind it, as the dock has, up under the
    // status bar; at the top, the page's own background shows.
    let bar = shell::base_color(app);
    let scrolled = egui::remap_clamp(app.page_scrolled, 0.0..=24.0, 0.0..=1.0);
    ui.painter().rect_filled(Rect::from_min_max(full.min, pos2(full.right(), top.bottom())), 0.0, bar.gamma_multiply(scrolled));
    let mut row = ui.new_child(UiBuilder::new().max_rect(top.shrink2(vec2(SIDE, 0.0))).layout(egui::Layout::left_to_right(egui::Align::Center)));
    top_row(app, &mut row, &page);

    // The page runs on under the dock, to the screen's bottom edge, and scrolls clear of it.
    let page_rect = Rect::from_min_max(pos2(screen.left() + SIDE, top.bottom()), pos2(screen.right(), bottom));
    app.page_insets = [0.0, bottom - dock_top];
    let mut page_ui = ui.new_child(UiBuilder::new().scope_id(egui::Id::unique("main-page")).max_rect(page_rect));
    page_ui.set_clip_rect(Rect::from_min_max(page_rect.min, pos2(full.right(), bottom)));
    super::pages::page(app, &mut page_ui, now);
    // The page fades in under the top row rather than being cut off by it.
    let fade = Rect::from_min_size(pos2(full.left(), top.bottom()), vec2(full.width(), 16.0));
    shell::vgradient(ui.painter(), fade, bar.gamma_multiply(scrolled), Color32::TRANSPARENT);

    ctx.data_mut(|d| d.get_temp_mut_or_default::<Grabs>(grabs_id()).mini = None);
    if !docked_away(app) {
        dock(app, ui, Rect::from_min_max(pos2(screen.left(), dock_top), pos2(screen.right(), full.bottom())), screen.bottom(), tab);
    }
    account_sheet(app, &ctx, full, screen);
}

/// Android's Back: whatever's open over the page closes first, then Now playing, then the
/// page before; on the first page the app goes to the background, as others do.
pub(super) fn back(app: &mut App, ctx: &egui::Context) {
    if !ctx.input(|i| i.key_pressed(egui::Key::BrowserBack)) {
        return;
    }
    let sheet = ctx.data(|d| d.get_temp::<bool>(account_id())).unwrap_or(false);
    if sheet {
        ctx.data_mut(|d| d.insert_temp(account_id(), false));
    } else if app.dialog.is_some() || egui::Popup::is_any_open(ctx) || ctx.memory(|m| m.top_modal_layer()).is_some() || app.selection.active {
        // Their own Esc closes them (and select mode), drawn after this.
        ctx.input_mut(|i| i.events.push(egui::Event::Key { key: egui::Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE }));
    } else if app.settings_open && app.settings_page {
        // From a category of Settings, to their list.
        app.settings_page = false;
    } else if app.np_open && !app.fullscreen && app.np_tab != super::NpTab::Art {
        app.np_tab = super::NpTab::Art;
    } else if app.fullscreen || app.np_open || app.settings_open || app.search_all_shown().is_some() || !app.back.is_empty() {
        app.nav_back(ctx);
    } else {
        crate::android::bridge::to_background();
    }
}

fn top_row(app: &mut App, ui: &mut Ui, page: &Page) {
    ui.spacing_mut().item_spacing.x = 8.0;
    match page {
        Page::Search(_) => shell::search_box(app, ui, ui.available_width()),
        Page::Home | Page::Explore | Page::Library(_) => {
            let (r, resp) = ui.allocate_exact_size(vec2(48.0, 48.0), Sense::click());
            let resp = named(resp, crate::tr!("settings-account"));
            shell::avatar(app, ui, egui::Rect::from_center_size(r.center(), vec2(32.0, 32.0)), 16.0);
            if resp.clicked() {
                ui.ctx().data_mut(|d| d.insert_temp(account_id(), true));
            }
        }
        _ => {
            ui.add_space(-12.0);
            if widgets::icon_button(ui, icon::CHEVRON_LEFT, 24.0, crate::tr!("nav-back"), false).clicked() {
                app.nav_back(ui.ctx());
            }
            // A list's name comes up beside Back once its own has scrolled away under it.
            let shown = egui::remap_clamp(app.page_scrolled, 300.0..=360.0, 0.0..=1.0);
            if let Page::Playlist(id) | Page::Album(id) = page
                && shown > 0.0
                && let Some(title) = app.opened(id).map(|o| o.c.title.clone())
            {
                let r = ui.available_rect_before_wrap();
                text_at(ui, pos2(r.left(), r.center().y - 10.0), &title, theme::semibold(16.0), theme::text().gamma_multiply(shown), r.width() - 48.0);
            }
        }
    }
    if app.loading {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), widgets::loader);
    }
}

/// The mini player over the tabs, on a fade from the page.
fn dock(app: &mut App, ui: &mut Ui, area: Rect, tabs_bottom: f32, tab: Tab) {
    let base = shell::base_color(app);
    let fade = Rect::from_min_max(area.min - vec2(0.0, 40.0), pos2(area.right(), area.top()));
    shell::vgradient(ui.painter(), fade, Color32::TRANSPARENT, base);
    ui.painter().rect_filled(area, 0.0, base);
    // Over the page: a touch here never reaches what's scrolled under it.
    let swallow = ui.interact(area, ui.scope_id().with("phone-dock"), Sense::click_and_drag());
    pull_under(ui.ctx(), 0, swallow.id);

    if app.current().is_some() {
        let r = Rect::from_min_size(area.min + vec2(8.0, 0.0), vec2(area.width() - 16.0, MINI_H));
        let layer = ui.layer_id();
        ui.ctx().data_mut(|d| {
            let g = d.get_temp_mut_or_default::<Grabs>(grabs_id());
            (g.mini, g.layer) = (Some(r), Some(layer));
        });
        mini_player(app, ui, r);
    }

    let tabs = Rect::from_min_max(pos2(area.left(), tabs_bottom - TABS_H), pos2(area.right(), tabs_bottom));
    let w = tabs.width() / Tab::ALL.len() as f32;
    for (i, t) in Tab::ALL.into_iter().enumerate() {
        let r = Rect::from_min_size(pos2(tabs.left() + w * i as f32, tabs.top()), vec2(w, TABS_H));
        let resp = named(ui.interact(r, ui.scope_id().with(("phone-tab", i)), Sense::click()), t.label());
        let on = t == tab;
        let fg = if on { theme::text() } else { theme::text_dim() };
        if on {
            // Material 3's indicator: a pill behind the icon.
            ui.painter().rect_filled(Rect::from_center_size(pos2(r.center().x, r.top() + 22.0), vec2(56.0, 30.0)), 15.0, theme::glass(0.12));
        }
        icon_at(ui, pos2(r.center().x, r.top() + 22.0), t.glyph(), 22.0, fg);
        let font = if on { theme::semibold(12.0) } else { theme::regular(12.0) };
        ui.painter().text(pos2(r.center().x, r.top() + 48.0), Align2::CENTER_CENTER, t.label(), font, fg);
        if resp.clicked() {
            go(app, t);
        }
    }
}

fn go(app: &mut App, t: Tab) {
    let page = match t {
        Tab::Home => Page::Home,
        Tab::Explore => Page::Explore,
        Tab::Library => match &app.page {
            Page::Library(tab) => Page::Library(*tab),
            _ => Page::Library(LibTab::Playlists),
        },
        Tab::Search => {
            // The box takes the keyboard, on what was searched last.
            app.search_refocus = true;
            match &app.page {
                Page::Search(q) => Page::Search(q.clone()),
                _ => Page::Search(app.search_text.trim().to_owned()),
            }
        }
    };
    app.actions.push(Action::Go(page));
}

/// The song playing: its cover, title and artists, Like and Play/Pause, and how far it's got.
/// A tap opens Now playing; a finger pulls it up from here (`np_pull`).
fn mini_player(app: &mut App, ui: &mut Ui, r: Rect) {
    let Some(t) = app.current().cloned() else { return };
    let resp = ui.interact(r, ui.scope_id().with("phone-mini"), Sense::click());
    let resp = named(resp, crate::tr!("ui-open-now-playing"));
    // Sideways it skips, as Spotify's: left to the next song, right to the one before, which
    // then comes in from the other side.
    let key = ui.scope_id().with("phone-mini-slide");
    let (x, flung) = slide(ui.ctx(), key, ui.layer_id(), r, r.width() * 0.35, (true, true));
    if let Some(way) = flung {
        if way < 0.0 { app.next() } else { app.prev() }
        slide_enter(ui.ctx(), key, -way * r.width() * 0.4);
    }
    let fill = theme::lerp_color(app.accent_color(), Color32::BLACK, 0.72);
    ui.painter().rect_filled(r, 8.0, fill);
    let play = Rect::from_center_size(pos2(r.right() - 28.0, r.center().y), vec2(48.0, 48.0));
    let like = play.translate(vec2(-48.0, 0.0));
    // The song slides; its buttons stay.
    let mut song = ui.new_child(UiBuilder::new().max_rect(r));
    song.set_clip_rect(Rect::from_min_max(r.min, pos2(like.left(), r.bottom())).intersect(ui.clip_rect()));
    let art = Rect::from_min_size(pos2(r.left() + 8.0 + x, r.center().y - 20.0), vec2(40.0, 40.0));
    paint_cover(&song, art, &t.thumbs, 4.0, 1.0);
    let text_w = like.left() - art.right() - 16.0 + x;
    text_at(&song, pos2(art.right() + 12.0, r.center().y - 18.0), &t.title, theme::semibold(14.0), theme::text(), text_w);
    text_at(&song, pos2(art.right() + 12.0, r.center().y + 1.0), &t.artist_line(), theme::regular(12.0), theme::text_dim(), text_w);

    let liked = app.heard_liked();
    let lresp = named(ui.interact(like, ui.scope_id().with("phone-mini-like"), Sense::click()), if liked { crate::tr!("ui-unlike") } else { crate::tr!("ui-like") });
    widgets::heart(ui, like.center(), 22.0, if liked { 1.0 } else { 0.0 }, if liked { theme::RED } else { theme::text() }, theme::RED);
    if lresp.clicked()
        && let Some(a) = app.heard_like_action(!liked)
    {
        app.actions.push(a);
    }

    let playing = app.playing();
    let presp = named(ui.interact(play, ui.scope_id().with("phone-mini-play"), Sense::click()), if playing { crate::tr!("ui-pause") } else { crate::tr!("ui-play") });
    icon_at(ui, play.center(), if playing { icon::PAUSE } else { icon::PLAY }, 24.0, theme::text());
    if presp.clicked() {
        app.actions.push(Action::TogglePlay);
    }

    let status = &app.audio.status;
    let total = status.duration().map(|d| d.as_secs_f32()).or(t.duration.map(|d| d as f32)).unwrap_or(0.0);
    if total > 0.0 {
        let f = (status.position_smooth().as_secs_f32() / total).clamp(0.0, 1.0);
        let line = Rect::from_min_max(pos2(r.left() + 8.0, r.bottom() - 2.0), pos2(r.right() - 8.0, r.bottom()));
        ui.painter().rect_filled(line, 0.0, theme::glass(0.25));
        ui.painter().rect_filled(line.with_max_x(line.left() + line.width() * f), 0.0, theme::text());
        if playing {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));
        }
    }
    if resp.clicked() {
        app.actions.push(Action::OpenNowPlaying(true));
    }
}

/// Where a finger may pull Now playing from, and what it may drag while doing so.
#[derive(Clone, Default)]
struct Grabs {
    /// The mini player, as last drawn.
    mini: Option<Rect>,
    /// What only swallows input under the finger: the dock (0) and Now playing's sheet (1).
    under: [Option<egui::Id>; 2],
    /// The dock's layer.
    layer: Option<egui::LayerId>,
}

fn grabs_id() -> egui::Id {
    egui::Id::unique("np-pull-grabs")
}

/// `id`, in `slot` of [`Grabs::under`], dragging is still a pull.
pub(super) fn pull_under(ctx: &egui::Context, slot: usize, id: egui::Id) {
    ctx.data_mut(|d| d.get_temp_mut_or_default::<Grabs>(grabs_id()).under[slot] = Some(id));
}

/// A sheet a finger pulls (`pull`), kept under `key` and stepped once a frame however often
/// it's asked: how far open it is, and `Some(open)` when a finger let it go toward the other
/// end. `grab` says, from how far open it is, where a finger may take it.
#[allow(clippy::too_many_arguments)]
fn drive(ctx: &egui::Context, key: egui::Id, layers: &[egui::LayerId], open: bool, extent: f32, axis: egui::Vec2, grab: impl FnOnce(f32) -> Vec<Rect>, taken: bool) -> (f32, Option<bool>) {
    let pass = ctx.cumulative_pass_nr();
    let (mut p, stepped) = ctx.data(|d| d.get_temp::<(Pull, Option<u64>)>(key)).unwrap_or_default();
    if stepped == Some(pass) {
        return (p.t, None);
    }
    let grab = grab(p.t);
    let (events, now, dt) = touches_on(ctx, layers);
    let feed = Feed {
        events: &events,
        now,
        dt,
        open,
        extent: extent.max(1.0),
        axis,
        grab: &grab,
        taken,
        // SwiftUI's default spring, at the listener's animation speed.
        settle: if theme::anim_off() { 0.0 } else { 0.5 / theme::anim_speed() },
    };
    let to = p.step(&feed);
    if p.moving(to.unwrap_or(open)) {
        ctx.request_repaint();
    }
    let t = p.t;
    ctx.data_mut(|d| d.insert_temp(key, (p, Some(pass))));
    (t, to)
}

/// This frame's input, less any touch that lands where none of `layers` is on top: what's
/// covered (by Now playing, a menu, a sheet) doesn't take a finger meant for what covers it.
fn touches_on(ctx: &egui::Context, layers: &[egui::LayerId]) -> (Vec<egui::Event>, f64, f32) {
    let (mut events, now, dt) = ctx.input(|i| (i.events.clone(), i.time, i.stable_dt.min(1.0 / 30.0)));
    // The pages and the dock are on the background, which isn't an area.
    events.retain(|e| match e {
        egui::Event::Touch { phase: egui::TouchPhase::Start, pos, .. } => layers.contains(&ctx.layer_id_at(*pos).unwrap_or_else(egui::LayerId::background)),
        _ => true,
    });
    (events, now, dt)
}

/// A finger sliding `area` sideways (`pull::Slide`), kept under `key` and stepped once a
/// frame: how far off its place it is, and which way it was flung, if far enough (`reach`).
pub(super) fn slide(ctx: &egui::Context, key: egui::Id, layer: egui::LayerId, area: Rect, reach: f32, ways: (bool, bool)) -> (f32, Option<f32>) {
    let pass = ctx.cumulative_pass_nr();
    let (mut s, stepped) = ctx.data(|d| d.get_temp::<(Slide, Option<u64>)>(key)).unwrap_or_default();
    if stepped == Some(pass) {
        return (s.x, None);
    }
    let (events, now, dt) = touches_on(ctx, &[layer]);
    let settle = if theme::anim_off() { 0.0 } else { 0.5 / theme::anim_speed() };
    let flung = s.step(&SlideFeed { events: &events, now, dt, area, reach, ways, settle });
    if s.moving() {
        ctx.request_repaint();
    }
    let x = s.x;
    ctx.data_mut(|d| d.insert_temp(key, (s, Some(pass))));
    (x, flung)
}

/// Put the slide under `key` `x` off its place, to come in from there.
fn slide_enter(ctx: &egui::Context, key: egui::Id, x: f32) {
    ctx.data_mut(|d| d.get_temp_mut_or_default::<(Slide, Option<u64>)>(key).0.enter_from(x));
}

/// How far up Now playing is, 0 to 1. A finger pulls it up from the mini player and down
/// from anywhere on it that nothing else drags; a tap, Back or the chevron sends it on the
/// same spring.
pub(super) fn np_pull(app: &mut App, ctx: &egui::Context) -> f32 {
    let screen = ctx.viewport_rect();
    let g = ctx.data(|d| d.get_temp::<Grabs>(grabs_id())).unwrap_or_default();
    let taken = ctx.dragged_id().is_some_and(|d| !g.under.contains(&Some(d)));
    let open = app.np_open && app.current().is_some();
    let sheet = |t: f32| (t > 0.0).then(|| screen.translate(vec2(0.0, screen.height() * (1.0 - t))).intersect(screen));
    let layers = [g.layer.unwrap_or_else(egui::LayerId::background), super::nowplaying::layer()];
    let (t, to) = drive(ctx, egui::Id::unique("np-pull"), &layers, open, screen.height(), vec2(0.0, -1.0), |t| g.mini.into_iter().chain(sheet(t)).collect(), taken);
    if let Some(open) = to
        && app.current().is_some()
    {
        // `Action::OpenNowPlaying`, but now, so the spring heads there from this frame.
        app.np_open = open;
    }
    t
}

/// How far a menu's bottom sheet (`widgets::sheet`) is up, 0 to 1: it slides up as it opens,
/// and a finger pulls it down to close it, on Now playing's spring. `rect` is where it sits
/// when up. Closes the menu once pulled away.
pub(super) fn menu_pull(ctx: &egui::Context, id: egui::Id, rect: Rect) -> f32 {
    let closing_id = id.with("closing");
    let closing = ctx.data(|d| d.get_temp::<bool>(closing_id)).unwrap_or(false);
    let (t, to) = drive(ctx, id.with("pull"), &[egui::LayerId::new(egui::Order::Foreground, id)], !closing, rect.height(), vec2(0.0, -1.0), |_| vec![rect], ctx.dragged_id().is_some());
    let closing = closing || to == Some(false);
    ctx.data_mut(|d| d.insert_temp(closing_id, closing));
    if closing && t <= 0.001 {
        egui::Popup::close_id(ctx, id);
    }
    t
}

/// Forget a closed menu's sheet, so it slides up again next time.
pub(super) fn menu_pull_forget(ctx: &egui::Context, id: egui::Id) {
    ctx.data_mut(|d| {
        d.remove::<(Pull, Option<u64>)>(id.with("pull"));
        d.remove::<bool>(id.with("closing"));
    });
}

/// From the left, over a scrim: the account, then what the desktop's sidebar has besides the
/// pages the tabs go to.
fn account_sheet(app: &mut App, ctx: &egui::Context, full: Rect, screen: Rect) {
    let open = ctx.data(|d| d.get_temp::<bool>(account_id())).unwrap_or(false);
    let close = || ctx.data_mut(|d| d.insert_temp(account_id(), false));
    let w = (screen.width() * 0.85).min(320.0);
    // A finger anywhere pulls it back to the left, as with Now playing's sheet.
    let (t, to) = drive(ctx, egui::Id::unique("phone-account-pull"), &[egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("phone-account-area"))], open, w, vec2(1.0, 0.0), |t| if t > 0.0 { vec![full] } else { vec![] }, ctx.dragged_id().is_some());
    if to == Some(false) {
        close();
    }
    if t <= 0.0 {
        return;
    }
    let sheet = Rect::from_min_size(pos2(full.left() - w * (1.0 - t), full.top()), vec2(w + screen.left() - full.left(), full.height()));
    egui::Area::new(egui::Id::unique("phone-account-area")).order(egui::Order::Foreground).fixed_pos(full.min).show(ctx, |ui| {
        // Allocated, so the area spans the screen and a tap beside the sheet lands here.
        let scrim = ui.allocate_rect(full, Sense::click());
        ui.painter().rect_filled(full, 0.0, theme::shade(0.5 * t));
        if scrim.clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            close();
        }
        ui.painter().rect_filled(sheet, egui::CornerRadius { nw: 0, sw: 0, ne: 16, se: 16 }, shell::base_color(app));
        ui.interact(sheet, ui.scope_id().with("sheet"), Sense::click());
        let inner = Rect::from_min_max(pos2(sheet.right() - w + 16.0, screen.top() + 16.0), pos2(sheet.right() - 16.0, screen.bottom() - 16.0));
        let mut ui = ui.new_child(UiBuilder::new().max_rect(inner).layout(egui::Layout::top_down(egui::Align::Min)));
        ui.spacing_mut().item_spacing.y = 0.0;

        // Who's signed in, to the account's settings.
        let (r, resp) = ui.allocate_exact_size(vec2(inner.width(), 64.0), Sense::click());
        let name = app.account_name.clone().filter(|_| app.logged_in).unwrap_or_else(|| crate::tr!("nav-sign-in").to_owned());
        let resp = named(resp, &name);
        shell::avatar(app, &ui, Rect::from_center_size(pos2(r.left() + 24.0, r.center().y), vec2(48.0, 48.0)), 24.0);
        text_at(&ui, pos2(r.left() + 60.0, r.center().y - 19.0), &name, theme::semibold(16.0), theme::text(), r.width() - 60.0);
        if app.logged_in {
            text_at(&ui, pos2(r.left() + 60.0, r.center().y + 3.0), crate::tr!("settings-account"), theme::regular(13.0), theme::text_dim(), r.width() - 60.0);
        }
        if resp.clicked() {
            app.settings_tab = super::pages::SettingsTab::Account;
            app.settings_page = true;
            app.actions.push(Action::Go(Page::Settings));
            close();
        }
        ui.add_space(12.0);
        ui.painter().hline(inner.x_range(), ui.cursor().top(), egui::Stroke::new(1.0, theme::glass(0.1)));
        ui.add_space(12.0);

        let jam = match app.jam.member_count() {
            n if app.jam.active() && n > 0 => crate::tr!("jam-listening-count", count = n),
            _ => crate::tr!("nav-listen-together").to_owned(),
        };
        let rows: [(char, &str, Page); 3] = [
            (icon::USERS, &jam, Page::Jam),
            (icon::MUSIC, crate::tr!("transfer-title"), Page::Transfer),
            (icon::SETTINGS, crate::tr!("settings-title"), Page::Settings),
        ];
        for (glyph, label, page) in rows {
            let (r, resp) = ui.allocate_exact_size(vec2(inner.width(), 52.0), Sense::click());
            let resp = named(resp, label);
            if resp.is_pointer_button_down_on() {
                ui.painter().rect_filled(r, 12.0, theme::glass(0.08));
            }
            icon_at(&ui, pos2(r.left() + 12.0, r.center().y), glyph, 22.0, theme::text());
            text_at(&ui, pos2(r.left() + 48.0, r.center().y - 10.0), label, theme::regular(16.0), theme::text(), r.width() - 48.0);
            if resp.clicked() {
                app.actions.push(Action::Go(page));
                close();
            }
        }
        if super::transfer::sidebar_visible(app, ui.input(|i| i.time)) {
            ui.add_space(12.0);
            super::transfer::sidebar_card(app, &mut ui, false, 1.0, 24.0);
        }
    });
}

/// Now playing on a phone, on the sheet `nowplaying::overlay` slides up over the whole
/// screen: the song with its controls, or with Up next, Lyrics, Related or Comments, a
/// sheet over it with the song in a row above.
pub(super) fn now_playing(app: &mut App, ui: &mut Ui, sheet: Rect, now: f64) {
    let Some(track) = app.current().cloned() else { return };
    let ctx = ui.ctx().clone();
    let (full, safe) = (ctx.viewport_rect(), ctx.content_rect());
    let area = Rect::from_min_max(sheet.min + (safe.min - full.min), sheet.max - (full.max - safe.max));
    // Opened again (not drawn last frame): on the song, whatever panel it was left on.
    let drawn = egui::Id::unique("phone-np-drawn");
    let pass = ctx.cumulative_pass_nr();
    if ctx.data(|d| d.get_temp::<u64>(drawn)).is_none_or(|p| p + 1 < pass) {
        app.np_tab = super::NpTab::Art;
    }
    ctx.data_mut(|d| d.insert_temp(drawn, pass));
    if app.np_tab == super::NpTab::Art {
        np_song(app, ui, area, &track, now);
    } else {
        np_panel(app, ui, area, sheet, &track, now);
    }
}

/// The panels' names, in the order of their tabs: Comments only where they're shown.
fn np_tabs(app: &App) -> Vec<(super::NpTab, &'static str)> {
    use super::NpTab;
    let mut tabs = vec![(NpTab::UpNext, crate::tr!("ui-up-next")), (NpTab::Lyrics, crate::tr!("settings-lyrics")), (NpTab::Related, crate::tr!("player-related"))];
    if app.show_comments {
        tabs.push((NpTab::Comments, crate::tr!("player-comments")));
    }
    tabs
}

fn np_song(app: &mut App, ui: &mut Ui, area: Rect, track: &crate::model::Track, _now: f64) {
    use super::nowplaying as np;
    let heard = app.playing_track().cloned().unwrap_or_else(|| track.clone());
    // The header: close, where it's playing from, the song's menu.
    let header = Rect::from_min_size(area.min, vec2(area.width(), TOP_H));
    let close = Rect::from_center_size(pos2(header.left() + 28.0, header.center().y), vec2(48.0, 48.0));
    let cresp = named(ui.interact(close, ui.scope_id().with("np-close"), Sense::click()), crate::tr!("ui-close-now-playing"));
    icon_at(ui, close.center(), icon::CHEVRON_DOWN, 24.0, theme::text());
    if cresp.clicked() {
        app.np_open = false;
    }
    let mut menu = ui.new_child(UiBuilder::new().max_rect(Rect::from_center_size(pos2(header.right() - 28.0, header.center().y), vec2(48.0, 48.0))).layout(egui::Layout::centered_and_justified(egui::Direction::LeftToRight)));
    np::options_menu(app, &mut menu, &heard, app.np_tab == super::NpTab::Lyrics, false);
    if let Some((label, name, target)) = app.playing_from() {
        let mid = Rect::from_min_max(pos2(close.right() + 4.0, header.top()), pos2(header.right() - 60.0, header.bottom()));
        let resp = named(ui.interact(mid, ui.scope_id().with("np-from"), Sense::click()), &name);
        let g = ui.painter().layout_no_wrap(label.to_owned(), theme::regular(12.0), theme::text_dim());
        ui.painter().galley(pos2(mid.center().x - g.size().x.min(mid.width()) / 2.0, mid.center().y - 17.0), g, theme::text_dim());
        let n = widgets::galley_based(ui, &name, theme::semibold(14.0), theme::text(), mid.width(), widgets::ui_base());
        ui.painter().galley(pos2(mid.center().x - n.size().x / 2.0, mid.center().y + 1.0), n, theme::text());
        if resp.clicked() {
            app.np_open = false;
            app.actions.push(Action::Open(target));
        }
    }

    // The Song/Video switch, where there's a choice.
    let mut y = header.bottom();
    if np::switch_shown(app, track) {
        np::song_video_switch(app, ui, Rect::from_min_size(pos2(area.left(), y), vec2(area.width(), 44.0)));
        y += 48.0;
    }

    // What's under the cover, from the bottom up: tabs 48, a row of extras 48, the
    // transport 80, the seek line with its times 44, the title 60.
    let x0 = area.left() + 24.0;
    let w = area.width() - 48.0;
    let below = 48.0 + 48.0 + 80.0 + 44.0 + 60.0;
    let side = w.min(area.bottom() - y - below - 8.0).max(120.0);
    let art = Rect::from_min_size(pos2(area.center().x - side / 2.0, y + 4.0), vec2(side, side));
    match app.shown_video().cloned() {
        Some(video) => np::video_stage(app, ui, art, &video),
        None => paint_cover(ui, art, &track.thumbs, 8.0, 1.0),
    }
    y = art.bottom() + 16.0;

    // Title and artists, Like at the end.
    let like = Rect::from_center_size(pos2(area.right() - 36.0, y + 24.0), vec2(48.0, 48.0));
    let tw = like.left() - x0 - 8.0;
    text_at(ui, pos2(x0, y), &track.title, theme::bold(22.0), theme::text(), tw);
    let artists = text_at(ui, pos2(x0, y + 30.0), &track.artist_line(), theme::regular(15.0), theme::text_dim(), tw);
    if let Some(id) = track.artists.first().and_then(|a| a.id.clone())
        && named(ui.interact(artists, ui.scope_id().with("np-artist"), Sense::click()), &track.artist_line()).clicked()
    {
        app.np_open = false;
        app.actions.push(Action::Open(crate::model::Target::Artist(id)));
    }
    let liked = app.heard_liked();
    let lresp = named(ui.interact(like, ui.scope_id().with("np-like"), Sense::click()), if liked { crate::tr!("ui-unlike") } else { crate::tr!("ui-like") });
    widgets::heart(ui, like.center(), 24.0, if liked { 1.0 } else { 0.0 }, if liked { theme::RED } else { theme::text() }, theme::RED);
    if lresp.clicked()
        && let Some(a) = app.heard_like_action(!liked)
    {
        app.actions.push(a);
    }
    y += 60.0;

    // The seek line, the times under it.
    let (pos, total) = np::song_times(app, track);
    let pos = app.seek_drag.unwrap_or(pos);
    np::seek_line(app, ui, Rect::from_min_size(pos2(x0, y), vec2(w, 24.0)), egui::Id::unique("np-phone-seek"), (pos, total), theme::text());
    ui.painter().text(pos2(x0, y + 26.0), Align2::LEFT_TOP, super::fmt_time(pos as u32), theme::regular(12.0), theme::text_dim());
    ui.painter().text(pos2(x0 + w, y + 26.0), Align2::RIGHT_TOP, super::fmt_time(total as u32), theme::regular(12.0), theme::text_dim());
    if app.playing() {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));
    }
    y += 44.0;

    // Shuffle, Previous, Play, Next, Repeat.
    let row = Rect::from_min_size(pos2(area.left() + 16.0, y), vec2(area.width() - 32.0, 80.0));
    let step = (row.width() - 48.0) / 4.0;
    let at = |i: usize| pos2(row.left() + 24.0 + step * i as f32, row.center().y);
    let accent = app.accent_color();
    let button = |ui: &Ui, i: usize, glyph: char, name: &str, on: bool| {
        let r = Rect::from_center_size(at(i), vec2(48.0, 48.0));
        let resp = named(ui.interact(r, ui.scope_id().with(("np-ctl", i)), Sense::click()), name);
        icon_at(ui, r.center(), glyph, if i == 1 || i == 3 { 28.0 } else { 22.0 }, if on { accent } else { theme::text() });
        if on {
            ui.painter().circle_filled(r.center() + vec2(0.0, 18.0), 2.0, accent);
        }
        resp.clicked()
    };
    if button(ui, 0, icon::SHUFFLE, crate::tr!("ui-shuffle"), app.queue.shuffled()) {
        app.toggle_shuffle();
    }
    if button(ui, 1, icon::SKIP_BACK, crate::tr!("ui-previous"), false) {
        app.prev();
    }
    if button(ui, 3, icon::SKIP_FORWARD, crate::tr!("ui-next"), false) {
        app.next();
    }
    let (rep, rep_on) = match app.queue.repeat {
        super::Repeat::Off => (icon::REPEAT, false),
        super::Repeat::All => (icon::REPEAT, true),
        super::Repeat::One => (icon::REPEAT_1, true),
    };
    if button(ui, 4, rep, crate::tr!("ui-repeat"), rep_on) {
        app.queue.repeat = app.queue.repeat.next();
    }
    let playing = app.playing();
    let pr = Rect::from_center_size(at(2), vec2(64.0, 64.0));
    let presp = named(ui.interact(pr, ui.scope_id().with("np-play"), Sense::click()), if playing { crate::tr!("ui-pause") } else { crate::tr!("ui-play") });
    ui.painter().circle_filled(pr.center(), 32.0, if presp.is_pointer_button_down_on() { theme::text_dim() } else { theme::text() });
    icon_at(ui, pr.center(), if playing { icon::PAUSE } else { icon::PLAY }, 28.0, theme::on_text());
    if presp.clicked() {
        app.actions.push(Action::TogglePlay);
    }
    y += 80.0;

    // Speed and effects.
    let tempo = Rect::from_center_size(pos2(area.right() - 36.0, y + 24.0), vec2(48.0, 48.0));
    shell::tempo_button(app, ui, tempo, 22.0, 1.0, accent, tempo.bottom());

    np_tab_row(app, ui, Rect::from_min_max(pos2(area.left(), area.bottom() - 48.0), area.max), false);
}

/// The panels' tabs. Over the song they open their sheet; on it, the one open is underlined.
fn np_tab_row(app: &mut App, ui: &Ui, row: Rect, on_sheet: bool) {
    let tabs = np_tabs(app);
    let w = row.width() / tabs.len() as f32;
    for (i, (tab, label)) in tabs.into_iter().enumerate() {
        let r = Rect::from_min_size(pos2(row.left() + w * i as f32, row.top()), vec2(w, row.height()));
        let resp = named(ui.interact(r, ui.scope_id().with(("np-tab", i)), Sense::click()), label);
        let on = on_sheet && app.np_tab == tab;
        let fg = if on { theme::text() } else { theme::text_dim() };
        ui.painter().text(r.center(), Align2::CENTER_CENTER, label, theme::semibold(13.0), fg);
        if on {
            ui.painter().hline(r.shrink2(vec2(12.0, 0.0)).x_range(), r.bottom() - 1.0, egui::Stroke::new(2.0, theme::text()));
        }
        if resp.clicked() {
            app.np_tab = tab;
        }
    }
}

/// Up next, Lyrics, Related or Comments, on a sheet under the song's row; the row, or the
/// sheet's handle, goes back to the song.
fn np_panel(app: &mut App, ui: &mut Ui, area: Rect, sheet: Rect, track: &crate::model::Track, now: f64) {
    use super::NpTab;
    // The song in a row: its cover, title and artists, Play/Pause.
    let row = Rect::from_min_size(area.min, vec2(area.width(), 64.0));
    let back = named(ui.interact(row, ui.scope_id().with("np-row"), Sense::click()), crate::tr!("ui-open-now-playing"));
    let art = Rect::from_min_size(pos2(row.left() + 16.0, row.center().y - 20.0), vec2(40.0, 40.0));
    paint_cover(ui, art, &track.thumbs, 4.0, 1.0);
    let play = Rect::from_center_size(pos2(row.right() - 32.0, row.center().y), vec2(48.0, 48.0));
    text_at(ui, pos2(art.right() + 12.0, row.center().y - 18.0), &track.title, theme::semibold(14.0), theme::text(), play.left() - art.right() - 20.0);
    text_at(ui, pos2(art.right() + 12.0, row.center().y + 1.0), &track.artist_line(), theme::regular(12.0), theme::text_dim(), play.left() - art.right() - 20.0);
    let playing = app.playing();
    let presp = named(ui.interact(play, ui.scope_id().with("np-row-play"), Sense::click()), if playing { crate::tr!("ui-pause") } else { crate::tr!("ui-play") });
    icon_at(ui, play.center(), if playing { icon::PAUSE } else { icon::PLAY }, 24.0, theme::text());
    if presp.clicked() {
        app.actions.push(Action::TogglePlay);
    } else if back.clicked() {
        app.np_tab = NpTab::Art;
    }

    // The sheet, to the screen's bottom edge.
    let body = Rect::from_min_max(pos2(sheet.left(), row.bottom()), sheet.max);
    ui.painter().rect_filled(body, egui::CornerRadius { nw: 16, ne: 16, sw: 0, se: 0 }, theme::lerp_color(shell::base_color(app), Color32::BLACK, 0.35));
    let handle = Rect::from_min_size(pos2(area.left(), body.top()), vec2(area.width(), 20.0));
    if named(ui.interact(handle, ui.scope_id().with("np-handle"), Sense::click()), crate::tr!("ui-open-now-playing")).clicked() {
        app.np_tab = NpTab::Art;
    }
    ui.painter().rect_filled(Rect::from_center_size(pos2(handle.center().x, handle.top() + 10.0), vec2(32.0, 4.0)), 2.0, theme::glass(0.3));
    let tabs = Rect::from_min_size(pos2(area.left(), handle.bottom()), vec2(area.width(), 48.0));
    np_tab_row(app, ui, tabs, true);
    ui.painter().hline(tabs.x_range(), tabs.bottom(), egui::Stroke::new(1.0, theme::glass(0.1)));

    let content = Rect::from_min_max(pos2(area.left() + 16.0, tabs.bottom() + 8.0), pos2(area.right() - 16.0, area.bottom()));
    let mut cui = ui.new_child(UiBuilder::new().max_rect(content).layout(egui::Layout::top_down(egui::Align::Min)));
    cui.set_clip_rect(content.intersect(ui.clip_rect()));
    match app.np_tab {
        NpTab::Lyrics if app.no_lyrics() => {
            cui.add_space(24.0);
            cui.label(egui::RichText::new(crate::tr!("player-no-lyrics")).font(theme::regular(15.0)).color(theme::text_dim()));
        }
        NpTab::Lyrics => super::nowplaying::lyrics_panel(app, &mut cui, content, now, false),
        NpTab::Related => super::related::panel(app, &mut cui, now),
        NpTab::Comments => super::comments::panel(app, &mut cui),
        _ => {
            queue_actions(app, &mut cui);
            shell::queue_list(app, &mut cui, "np");
        }
    }
}

/// Over Up next: where it's playing from, then Select, Save to a playlist and Clear.
fn queue_actions(app: &mut App, ui: &mut Ui) {
    ui.horizontal(|ui| {
        ui.set_min_height(48.0);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let picking = app.queue.sel.on;
            if !picking {
                if app.queue.entries.len() > usize::from(app.queue.index.is_some()) && widgets::icon_button(ui, icon::TRASH_2, 20.0, crate::tr!("ui-clear-queue"), false).clicked() {
                    app.actions.push(Action::QueueClear);
                }
                if app.logged_in && !app.queue.entries.is_empty() && widgets::icon_button(ui, icon::LIST_PLUS, 20.0, crate::tr!("ui-save-queue"), false).clicked() {
                    app.actions.push(Action::AddToPlaylist(app.queue.songs_once()));
                }
            }
            if !app.queue.entries.is_empty() {
                let what = if picking { crate::tr!("ui-done") } else { crate::tr!("ui-select") };
                if widgets::icon_button(ui, icon::LIST_CHECKS, 20.0, what, picking).clicked() {
                    if picking {
                        app.queue.sel.clear();
                    } else {
                        app.queue.sel.start();
                    }
                }
            }
        });
    });
}
