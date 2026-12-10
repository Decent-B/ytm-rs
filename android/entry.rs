//! Android: where NativeActivity starts the app. It points the desktop code's
//! environment hooks at the app's own folders, then runs the same `main`.

use std::path::Path;
use std::sync::OnceLock;

use android_activity::AndroidApp;

#[path = "bridge.rs"]
pub mod bridge;

static APP: OnceLock<AndroidApp> = OnceLock::new();

/// The activity, for `NativeOptions::android_app`.
pub fn app() -> Option<AndroidApp> {
    APP.get().cloned()
}

#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) {
    // /data/user/0/<package>/files; its sibling `cache` is the app's cache folder.
    let files = app.internal_data_path().expect("NativeActivity has an internal data path");
    let cache = files.parent().map_or_else(|| files.join("cache"), |p| p.join("cache"));
    let _ = std::fs::create_dir_all(&cache);
    let certs = cache.join("cacerts.pem");
    write_ca_bundle(&certs);
    // SAFETY: still single-threaded; nothing has read the environment yet.
    unsafe {
        std::env::set_var("YTM_DATA_DIR", &files);
        // `directories` and `std::env::temp_dir` look here; Android sets neither.
        std::env::set_var("HOME", &files);
        std::env::set_var("TMPDIR", &cache);
        // shortcut: logs to a file (adb shell run-as <package> cat files/ytm-rs.log), upgrade to logcat if needed.
        std::env::set_var("YTM_LOG", files.join("ytm-rs.log"));
        // The built-in OpenSSL knows no CA store on Android: give it the system's.
        std::env::set_var("SSL_CERT_FILE", &certs);
    }
    let _ = APP.set(app);
    crate::android::bridge::init();
    if let Err(e) = crate::main() {
        log::error!("app ended with an error: {e}");
    }
}

/// The system's CA certificates as one PEM file. Android names them by OpenSSL's old
/// subject hash, which today's OpenSSL doesn't look up, so a CApath won't do.
fn write_ca_bundle(to: &Path) {
    // Android 14+ keeps them in the Conscrypt APEX, older ones in /system.
    let dir = ["/apex/com.android.conscrypt/cacerts", "/system/etc/security/cacerts"]
        .into_iter()
        .find(|d| Path::new(d).is_dir());
    let Some(Ok(entries)) = dir.map(std::fs::read_dir) else { return };
    let mut pem = Vec::new();
    for entry in entries.flatten() {
        if let Ok(bytes) = std::fs::read(entry.path()) {
            pem.extend_from_slice(&bytes);
            pem.push(b'\n');
        }
    }
    let _ = std::fs::write(to, pem);
}
