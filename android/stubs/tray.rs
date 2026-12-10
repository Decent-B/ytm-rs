//! Android: no system tray. `Tray::new` fails as on a Linux desktop without one, so
//! "Close to tray" turns itself off; the media notification stands in for the menu.

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cmd {
    Click,
    Toggle,
    PlayPause,
    Next,
    Prev,
    Recognize,
    Quit,
}

pub fn double_click_time() -> std::time::Duration {
    std::time::Duration::from_millis(500)
}

#[derive(Debug)]
pub struct Unsupported(pub String);

impl std::fmt::Display for Unsupported {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Unsupported {}

pub struct Tray;

impl Tray {
    pub fn new(_icon: &crate::appicon::Variant, _wake: impl Fn() + Send + Sync + Clone + 'static) -> anyhow::Result<Self> {
        Err(Unsupported("Android has no system tray".into()).into())
    }
    pub fn set_shown(&mut self, _shown: bool) {}
    pub fn set_now(&mut self, _song: Option<(&str, &str)>, _playing: bool) {}
}

pub fn take() -> Vec<Cmd> {
    Vec::new()
}

pub fn interacting() -> bool {
    false
}

pub fn finish_interaction() {}
