//! ytm-rs: Android, where the media notification and lock screen controls live in the
//! app's Java (a MediaSession). This side holds no JNI: the app hands it a sink for
//! updates (`set_sink`) and passes the buttons pressed back in (`dispatch`); see
//! android/bridge.rs in ytm-rs.

use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use crate::{MediaControlEvent, MediaMetadata, MediaPlayback, MediaPosition, PlatformConfig};

/// A platform-specific error.
#[derive(Debug)]
pub struct Error;

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "Error")
    }
}

impl std::error::Error for Error {}

/// What the notification is told.
#[derive(Debug)]
pub enum AndroidUpdate {
    Metadata { title: String, artist: String, album: Option<String>, cover: Option<String>, duration: Option<Duration> },
    /// `state`: 0 stopped, 1 paused, 2 playing.
    Playback { state: i32, position: Duration },
}

static SINK: OnceLock<fn(AndroidUpdate)> = OnceLock::new();
type Handler = Box<dyn Fn(MediaControlEvent) + Send>;
static HANDLER: Mutex<Option<Handler>> = Mutex::new(None);

/// Where updates go: the app's Java bridge.
pub fn set_sink(sink: fn(AndroidUpdate)) {
    let _ = SINK.set(sink);
}

/// A button from the notification, lock screen or a headset. `cmd` as in Bridge.java:
/// 0 play, 1 pause, 2 toggle, 3 next, 4 previous, 5 stop, 6 seek to `arg` ms, 7 raise.
pub fn dispatch(cmd: i32, arg: i64) {
    let ev = match cmd {
        0 => MediaControlEvent::Play,
        1 => MediaControlEvent::Pause,
        2 => MediaControlEvent::Toggle,
        3 => MediaControlEvent::Next,
        4 => MediaControlEvent::Previous,
        5 => MediaControlEvent::Stop,
        6 => MediaControlEvent::SetPosition(MediaPosition(Duration::from_millis(arg.max(0) as u64))),
        7 => MediaControlEvent::Raise,
        _ => return,
    };
    if let Some(handler) = HANDLER.lock().unwrap().as_ref() {
        handler(ev);
    }
}

fn send(update: AndroidUpdate) {
    if let Some(sink) = SINK.get() {
        sink(update);
    }
}

/// A handle to OS media controls.
pub struct MediaControls;

impl MediaControls {
    /// Create media controls with the specified config.
    pub fn new(_config: PlatformConfig) -> Result<Self, Error> {
        Ok(Self)
    }

    /// Attach the media control events to a handler.
    pub fn attach<F>(&mut self, event_handler: F) -> Result<(), Error>
    where
        F: Fn(MediaControlEvent) + Send + 'static,
    {
        *HANDLER.lock().unwrap() = Some(Box::new(event_handler));
        Ok(())
    }

    /// Detach the event handler.
    pub fn detach(&mut self) -> Result<(), Error> {
        *HANDLER.lock().unwrap() = None;
        Ok(())
    }

    /// Set the current playback status.
    pub fn set_playback(&mut self, playback: MediaPlayback) -> Result<(), Error> {
        let at = |p: Option<MediaPosition>| p.map_or(Duration::ZERO, |p| p.0);
        send(match playback {
            MediaPlayback::Stopped => AndroidUpdate::Playback { state: 0, position: Duration::ZERO },
            MediaPlayback::Paused { progress } => AndroidUpdate::Playback { state: 1, position: at(progress) },
            MediaPlayback::Playing { progress } => AndroidUpdate::Playback { state: 2, position: at(progress) },
        });
        Ok(())
    }

    /// Set the metadata of the currently playing media item.
    pub fn set_metadata(&mut self, metadata: MediaMetadata) -> Result<(), Error> {
        send(AndroidUpdate::Metadata {
            title: metadata.title.unwrap_or_default().to_owned(),
            artist: metadata.artist.unwrap_or_default().to_owned(),
            album: metadata.album.map(str::to_owned),
            cover: metadata.cover_url.map(str::to_owned),
            duration: metadata.duration,
        });
        Ok(())
    }
}
