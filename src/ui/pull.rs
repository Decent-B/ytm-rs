//! A sheet a finger pulls open or shut, as on iOS (docs/research/04-motion-and-spotify.md):
//! it stays under the finger, and let go it settles on a critically damped spring that keeps
//! the finger's speed, toward where the flick would have carried it. A touch-down catches it
//! mid-way. Only touches count; a drag something else took (the seek line, a list) is theirs.

use egui::{Event, Pos2, Rect, TouchId, TouchPhase, Vec2};

/// How far a finger goes before it's a pull, points: iOS's drag hysteresis.
const SLOP: f32 = 10.0;
/// How much more along its way than across it goes, so a drag across isn't one.
const STEEP: f32 = 1.5;
/// How far a flick would carry on, seconds of its speed: UIScrollView's normal deceleration,
/// 0.998 per millisecond, summed.
const PROJECT: f32 = 0.998 / (1.0 - 0.998) / 1000.0;
/// The touch history the speed at let-go is taken from, seconds.
const HISTORY: f64 = 0.08;

/// How far open, 0 shut to 1 open, how fast, and the finger on it.
#[derive(Clone, Default)]
pub struct Pull {
    pub t: f32,
    /// Per second.
    v: f32,
    finger: Option<Finger>,
}

#[derive(Clone)]
struct Finger {
    id: TouchId,
    from: Pos2,
    /// Once it's a pull: `t` then, and how far along the finger was then.
    held: Option<(f32, f32)>,
    /// Recent (time, how far along), for the speed at let-go.
    trail: Vec<(f64, f32)>,
}

/// One frame's input.
pub struct Feed<'a> {
    pub events: &'a [Event],
    pub now: f64,
    pub dt: f32,
    /// Where it rests: open or shut.
    pub open: bool,
    /// How far a finger moves to take it from shut to open, points.
    pub extent: f32,
    /// The way a finger moves to open it: up is `(0, -1)`.
    pub axis: Vec2,
    /// Where a finger may start a pull.
    pub grab: &'a [Rect],
    /// Something else is dragging: the finger is theirs until it lifts.
    pub taken: bool,
    /// The spring's settling time, seconds; 0 jumps.
    pub settle: f32,
}

impl Pull {
    /// Whether a finger holds it or it's still on its way to `open`.
    pub fn moving(&self, open: bool) -> bool {
        self.finger.is_some() || self.v != 0.0 || self.t != if open { 1.0 } else { 0.0 }
    }

    /// One frame: `Some(open)` when a finger let it go toward the other end.
    pub fn step(&mut self, f: &Feed) -> Option<bool> {
        let mut rest = f.open;
        let mut changed = None;
        let along = |p: Pos2| p.to_vec2().dot(f.axis);
        let across = f.axis.rot90();
        for e in f.events {
            let Event::Touch { id, phase, pos, .. } = *e else { continue };
            match phase {
                TouchPhase::Start if self.finger.is_none() && f.grab.iter().any(|r| r.contains(pos)) => {
                    // Caught where it is.
                    self.v = 0.0;
                    self.finger = Some(Finger { id, from: pos, held: None, trail: vec![(f.now, along(pos))] });
                }
                TouchPhase::Move => {
                    let Some(fi) = self.finger.as_mut().filter(|fi| fi.id == id) else { continue };
                    fi.trail.push((f.now, along(pos)));
                    fi.trail.retain(|(at, _)| f.now - at <= HISTORY);
                    match fi.held {
                        Some((t0, a0)) => self.t = (t0 + (along(pos) - a0) / f.extent).clamp(0.0, 1.0),
                        None => {
                            let d = pos - fi.from;
                            let (a, c) = (d.dot(f.axis).abs(), d.dot(across).abs());
                            if f.taken || (c >= SLOP && c * STEEP > a) {
                                self.finger = None;
                            } else if a >= SLOP && a >= STEEP * c {
                                // From here, so it doesn't jump by the slop.
                                fi.held = Some((self.t, along(pos)));
                            }
                        }
                    }
                }
                TouchPhase::End => {
                    let Some(fi) = self.finger.take_if(|fi| fi.id == id) else { continue };
                    if fi.held.is_some() {
                        let (t0, a0) = fi.trail.first().copied().unwrap_or((f.now, along(pos)));
                        let speed = if f.now > t0 { (along(pos) - a0) / (f.now - t0) as f32 } else { 0.0 };
                        self.v = speed / f.extent;
                        rest = self.t + self.v * PROJECT > 0.5;
                        if rest != f.open {
                            changed = Some(rest);
                        }
                    }
                }
                TouchPhase::Cancel if self.finger.as_ref().is_some_and(|fi| fi.id == id) => self.finger = None,
                _ => {}
            }
        }
        if self.finger.is_none() {
            settle(&mut self.t, &mut self.v, if rest { 1.0 } else { 0.0 }, f.dt, f.settle, 1e-3);
        }
        changed
    }
}

/// `x` toward `to`, at speed `v`, on a critically damped spring of perceptual duration `secs`
/// (SwiftUI's `spring(duration:bounce: 0)`), solved exactly so a long frame can't blow it up.
/// Within `still` of `to`, and barely moving, it's there.
fn settle(x: &mut f32, v: &mut f32, to: f32, dt: f32, secs: f32, still: f32) {
    let w = std::f32::consts::TAU / secs.max(1e-3);
    let x0 = *x - to;
    let b = *v + w * x0;
    let decay = (-w * dt).exp();
    let mut off = (x0 + b * dt) * decay;
    *v = (b - w * (x0 + b * dt)) * decay;
    // A fast flick toward the end would carry it past; there it stops.
    if secs <= 0.0 || (off.abs() < still && v.abs() < still * 10.0) || (x0 != 0.0 && off.signum() != x0.signum()) {
        off = 0.0;
        *v = 0.0;
    }
    *x = to + off;
}

/// A finger sliding something sideways off its place, a row or the mini player, as Spotify's
/// swipes: it follows the finger once the finger is clearly going sideways, and let go it
/// springs back, having said which way it was flung if it went far enough.
#[derive(Clone, Default)]
pub struct Slide {
    /// How far off its place, points: right is positive.
    pub x: f32,
    v: f32,
    finger: Option<Finger>,
}

/// One frame's input for a [`Slide`].
pub struct SlideFeed<'a> {
    pub events: &'a [Event],
    pub now: f64,
    pub dt: f32,
    /// Where a finger may start one.
    pub area: Rect,
    /// How far, flick included, a finger takes it for that to count.
    pub reach: f32,
    /// Which ways it goes: left, right.
    pub ways: (bool, bool),
    pub settle: f32,
}

impl Slide {
    /// Whether a finger holds it or it's still on its way back.
    pub fn moving(&self) -> bool {
        self.finger.is_some() || self.x != 0.0
    }

    /// Whether a finger has it, so whatever's under shouldn't take the touch as a tap.
    pub fn held(&self) -> bool {
        self.finger.as_ref().is_some_and(|fi| fi.held.is_some())
    }

    /// One frame: `Some(1.0)` when flung far enough right, `Some(-1.0)` left.
    pub fn step(&mut self, f: &SlideFeed) -> Option<f32> {
        let mut flung = None;
        for e in f.events {
            let Event::Touch { id, phase, pos, .. } = *e else { continue };
            match phase {
                TouchPhase::Start if self.finger.is_none() && f.area.contains(pos) => {
                    self.finger = Some(Finger { id, from: pos, held: None, trail: vec![(f.now, pos.x)] });
                }
                TouchPhase::Move => {
                    let Some(fi) = self.finger.as_mut().filter(|fi| fi.id == id) else { continue };
                    fi.trail.push((f.now, pos.x));
                    fi.trail.retain(|(at, _)| f.now - at <= HISTORY);
                    match fi.held {
                        Some((x0, from)) => {
                            let x = x0 + pos.x - from;
                            self.x = x.clamp(if f.ways.0 { f32::MIN } else { 0.0 }, if f.ways.1 { f32::MAX } else { 0.0 });
                        }
                        None => {
                            let d = pos - fi.from;
                            if d.y.abs() >= SLOP && d.y.abs() * STEEP > d.x.abs() {
                                // Scrolling the list, not this.
                                self.finger = None;
                            } else if d.x.abs() >= SLOP && d.x.abs() >= STEEP * d.y.abs() {
                                self.v = 0.0;
                                fi.held = Some((self.x, pos.x));
                            }
                        }
                    }
                }
                TouchPhase::End => {
                    let Some(fi) = self.finger.take_if(|fi| fi.id == id) else { continue };
                    if fi.held.is_some() {
                        let (t0, x0) = fi.trail.first().copied().unwrap_or((f.now, pos.x));
                        self.v = if f.now > t0 { (pos.x - x0) / (f.now - t0) as f32 } else { 0.0 };
                        let thrown = self.x + self.v * PROJECT;
                        if thrown.abs() >= f.reach && self.x.signum() == thrown.signum() && self.x != 0.0 {
                            flung = Some(thrown.signum());
                        }
                    }
                }
                TouchPhase::Cancel if self.finger.as_ref().is_some_and(|fi| fi.id == id) => self.finger = None,
                _ => {}
            }
        }
        if !self.held() {
            settle(&mut self.x, &mut self.v, 0.0, f.dt, f.settle, 0.5);
        }
        flung
    }

    /// Put it `x` off its place, with nothing holding it, to spring in from there: what's come
    /// in place of what was flung away arrives from the other side.
    pub fn enter_from(&mut self, x: f32) {
        self.x = x;
        self.v = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{TouchDeviceId, pos2};

    const AREA: Rect = Rect { min: pos2(0.0, 700.0), max: pos2(400.0, 760.0) };

    fn touch(phase: TouchPhase, y: f32) -> Event {
        Event::Touch { device_id: TouchDeviceId(1), id: TouchId(1), phase, pos: pos2(200.0, y), force: None }
    }

    fn feed<'a>(events: &'a [Event], now: f64, open: bool) -> Feed<'a> {
        Feed { events, now, dt: 1.0 / 60.0, open, extent: 800.0, axis: egui::vec2(0.0, -1.0), grab: std::slice::from_ref(&AREA), taken: false, settle: 0.5 }
    }

    /// A finger from `y` by `dy` over `secs`, a frame every 1/60 s; what letting go said.
    fn drag(p: &mut Pull, y: f32, dy: f32, secs: f64, open: bool) -> Option<bool> {
        p.step(&feed(&[touch(TouchPhase::Start, y)], 0.0, open));
        let n = (secs * 60.0).ceil() as usize;
        for i in 1..=n {
            p.step(&feed(&[touch(TouchPhase::Move, y + dy * i as f32 / n as f32)], i as f64 / 60.0, open));
        }
        p.step(&feed(&[touch(TouchPhase::End, y + dy)], n as f64 / 60.0, open))
    }

    fn run(p: &mut Pull, open: bool) {
        for _ in 0..120 {
            p.step(&feed(&[], 0.0, open));
        }
    }

    #[test]
    fn follows_the_finger_past_the_slop_without_jumping() {
        let mut p = Pull::default();
        p.step(&feed(&[touch(TouchPhase::Start, 740.0)], 0.0, false));
        p.step(&feed(&[touch(TouchPhase::Move, 735.0)], 0.01, false));
        assert_eq!(p.t, 0.0, "inside the slop");
        p.step(&feed(&[touch(TouchPhase::Move, 720.0)], 0.02, false));
        p.step(&feed(&[touch(TouchPhase::Move, 640.0)], 0.03, false));
        assert!((p.t - 0.1).abs() < 1e-4, "80 of 800 points: {}", p.t);
    }

    #[test]
    fn a_flick_opens_from_little_way_and_a_slow_short_pull_springs_back() {
        let mut p = Pull::default();
        assert_eq!(drag(&mut p, 740.0, -120.0, 0.1, false), Some(true), "a flick");
        run(&mut p, true);
        assert_eq!((p.t, p.moving(true)), (1.0, false));

        let mut p = Pull::default();
        assert_eq!(drag(&mut p, 740.0, -120.0, 1.0, false), None, "slow and short");
        run(&mut p, false);
        assert_eq!(p.t, 0.0);
    }

    #[test]
    fn past_halfway_stays_open_even_slowly() {
        let mut p = Pull::default();
        assert_eq!(drag(&mut p, 740.0, -500.0, 2.0, false), Some(true));
    }

    #[test]
    fn swiped_down_shuts() {
        let mut p = Pull { t: 1.0, ..Pull::default() };
        assert_eq!(drag(&mut p, 720.0, 150.0, 0.1, true), Some(false));
        run(&mut p, false);
        assert_eq!(p.t, 0.0);
    }

    #[test]
    fn never_leaves_its_ends() {
        let mut p = Pull::default();
        drag(&mut p, 740.0, -400.0, 0.05, false);
        for _ in 0..120 {
            p.step(&feed(&[], 0.0, true));
            assert!((0.0..=1.0).contains(&p.t), "{}", p.t);
        }
    }

    #[test]
    fn a_touch_down_catches_it_on_its_way() {
        let mut p = Pull::default();
        for _ in 0..6 {
            p.step(&feed(&[], 0.0, true));
        }
        let mid = p.t;
        assert!(mid > 0.0 && mid < 1.0);
        let grab = [Rect::EVERYTHING];
        p.step(&Feed { grab: &grab, ..feed(&[touch(TouchPhase::Start, 300.0)], 0.0, true) });
        p.step(&Feed { grab: &grab, ..feed(&[], 0.0, true) });
        assert_eq!(p.t, mid, "held where it was caught");
    }

    #[test]
    fn sideways_off_the_area_or_taken_is_not_a_pull() {
        let mut p = Pull::default();
        p.step(&feed(&[touch(TouchPhase::Start, 740.0)], 0.0, false));
        p.step(&feed(&[Event::Touch { device_id: TouchDeviceId(1), id: TouchId(1), phase: TouchPhase::Move, pos: pos2(260.0, 730.0), force: None }], 0.02, false));
        p.step(&feed(&[touch(TouchPhase::Move, 600.0)], 0.04, false));
        assert_eq!(p.t, 0.0, "sideways first");

        let mut p = Pull::default();
        assert_eq!(drag(&mut p, 300.0, -300.0, 0.1, false), None, "started off the area");

        let mut p = Pull::default();
        p.step(&feed(&[touch(TouchPhase::Start, 740.0)], 0.0, false));
        p.step(&Feed { taken: true, ..feed(&[touch(TouchPhase::Move, 700.0)], 0.02, false) });
        assert_eq!(p.step(&feed(&[touch(TouchPhase::End, 500.0)], 0.05, false)), None, "the seek line's");
    }

    #[test]
    fn a_sheet_from_the_left_follows_a_finger_across() {
        fn f(events: &[Event], now: f64) -> Feed<'_> {
            Feed { axis: egui::vec2(1.0, 0.0), extent: 300.0, grab: &[Rect::EVERYTHING], ..feed(events, now, true) }
        }
        let at = |phase, x: f32| Event::Touch { device_id: TouchDeviceId(1), id: TouchId(1), phase, pos: pos2(x, 400.0), force: None };
        let mut p = Pull { t: 1.0, ..Pull::default() };
        p.step(&f(&[at(TouchPhase::Start, 250.0)], 0.0));
        p.step(&f(&[at(TouchPhase::Move, 238.0)], 0.02));
        p.step(&f(&[at(TouchPhase::Move, 190.0)], 0.04));
        assert!((p.t - 1.0 + 48.0 / 300.0).abs() < 1e-4, "{}", p.t);
        assert_eq!(p.step(&f(&[at(TouchPhase::End, 150.0)], 0.06)), Some(false), "flicked shut");
    }

    fn sfeed(events: &[Event], now: f64) -> SlideFeed<'_> {
        SlideFeed { events, now, dt: 1.0 / 60.0, area: AREA, reach: 120.0, ways: (true, true), settle: 0.5 }
    }

    /// A finger from `x` by (`dx`, `dy`) over `secs`; which way it was flung, if it was.
    fn slide(s: &mut Slide, x: f32, dx: f32, dy: f32, secs: f64) -> Option<f32> {
        let at = |phase, x: f32, y: f32| [Event::Touch { device_id: TouchDeviceId(1), id: TouchId(1), phase, pos: pos2(x, y), force: None }];
        let mut out = s.step(&sfeed(&at(TouchPhase::Start, x, 730.0), 0.0));
        let n = (secs * 60.0).ceil() as usize;
        for i in 1..=n {
            let k = i as f32 / n as f32;
            out = out.or(s.step(&sfeed(&at(TouchPhase::Move, x + dx * k, 730.0 + dy * k), i as f64 / 60.0)));
        }
        out.or(s.step(&sfeed(&at(TouchPhase::End, x + dx, 730.0 + dy), n as f64 / 60.0)))
    }

    #[test]
    fn a_slide_follows_sideways_and_says_which_way_it_was_flung() {
        let mut s = Slide::default();
        assert_eq!(slide(&mut s, 100.0, 90.0, 4.0, 0.1), Some(1.0), "a flick right");
        let mut s = Slide::default();
        assert_eq!(slide(&mut s, 300.0, -200.0, 0.0, 1.0), Some(-1.0), "a slow, long one left");
        let mut s = Slide::default();
        assert_eq!(slide(&mut s, 100.0, 40.0, 0.0, 1.0), None, "short and slow");
        for _ in 0..120 {
            s.step(&sfeed(&[], 0.0));
        }
        assert_eq!((s.x, s.moving()), (0.0, false), "back in its place");
    }

    #[test]
    fn a_slide_leaves_a_scroll_alone() {
        let mut s = Slide::default();
        assert_eq!(slide(&mut s, 100.0, 30.0, 200.0, 0.2), None);
        assert_eq!(s.x, 0.0);
    }

    #[test]
    fn no_animation_jumps() {
        let mut p = Pull::default();
        p.step(&Feed { settle: 0.0, ..feed(&[], 0.0, true) });
        assert_eq!(p.t, 1.0);
    }
}
