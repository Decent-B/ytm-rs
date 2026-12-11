//! Android: calls into the app's Java (android/java/.../Bridge.java), and the native
//! methods it calls back: media buttons, sign-in results, picked files, the system bars' room.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicI32, AtomicI64, Ordering};
use std::sync::{Mutex, OnceLock};

use jni::objects::{GlobalRef, JClass, JIntArray, JObject, JObjectArray, JString, JValue};
use jni::sys::{jint, jlong};
use jni::{JNIEnv, JavaVM, NativeMethod};

const BRIDGE: &str = "dev.binhnguyen.ytmrs.Bridge";

struct Java {
    vm: JavaVM,
    /// The Application (ndk-context's), enough for the notification.
    context: GlobalRef,
    bridge: GlobalRef,
}

static JAVA: OnceLock<Java> = OnceLock::new();

/// Runs `f` with this thread attached to the VM, the app's context and the Bridge class.
fn with<R>(f: impl FnOnce(&mut JNIEnv, &JObject, &JClass) -> jni::errors::Result<R>) -> Option<R> {
    let java = JAVA.get()?;
    let mut env = java.vm.attach_current_thread().ok()?;
    let class = <&JClass>::from(java.bridge.as_obj());
    let result = f(&mut env, java.context.as_obj(), class);
    if env.exception_check().unwrap_or(false) {
        let _ = env.exception_describe();
        let _ = env.exception_clear();
    }
    result.map_err(|e| log::warn!("java bridge: {e}")).ok()
}

/// Once, before anything calls Java: finds Bridge through the app's class loader (a thread
/// Rust started only sees the system's) and registers the native methods.
pub fn init() {
    let ctx = ndk_context::android_context();
    // SAFETY: ndk-context holds the VM and the app context for the life of the process.
    let vm = unsafe { JavaVM::from_raw(ctx.vm().cast()) }.expect("the app's VM");
    let context = unsafe { JObject::from_raw(ctx.context().cast()) };
    let mut env = vm.attach_current_thread().expect("attach to the VM");
    let found = (|| -> jni::errors::Result<(GlobalRef, GlobalRef)> {
        let loader = env.call_method(&context, "getClassLoader", "()Ljava/lang/ClassLoader;", &[])?.l()?;
        let name = env.new_string(BRIDGE)?;
        let class = env.call_method(&loader, "loadClass", "(Ljava/lang/String;)Ljava/lang/Class;", &[JValue::Object(&name)])?.l()?;
        let class = JClass::from(class);
        env.register_native_methods(
            &class,
            &[
                NativeMethod { name: "mediaCommand".into(), sig: "(IJ)V".into(), fn_ptr: media_command as *mut _ },
                NativeMethod { name: "loginDone".into(), sig: "(JLjava/lang/String;Ljava/lang/String;)V".into(), fn_ptr: login_done as *mut _ },
                NativeMethod { name: "picked".into(), sig: "(J[Ljava/lang/String;)V".into(), fn_ptr: picked as *mut _ },
                NativeMethod { name: "insetsChanged".into(), sig: "(IIIII)V".into(), fn_ptr: insets_changed as *mut _ },
            ],
        )?;
        // Any that came before the natives were there.
        let last = JIntArray::from(env.get_static_field(&class, "insets", "[I")?.l()?);
        let mut px = [0; 5];
        env.get_int_array_region(&last, 0, &mut px)?;
        for (to, v) in INSETS.iter().zip(px) {
            to.store(v, Ordering::Relaxed);
        }
        Ok((env.new_global_ref(&context)?, env.new_global_ref(&class)?))
    })();
    drop(env);
    match found {
        Ok((context, bridge)) => {
            let _ = JAVA.set(Java { vm, context, bridge });
            souvlaki::set_sink(media);
        }
        Err(e) => log::error!("java bridge unavailable: {e}"),
    }
}

/// Requests waiting on Java, by the id handed to it.
static NEXT_ID: AtomicI64 = AtomicI64::new(1);
static LOGINS: Mutex<BTreeMap<i64, Box<dyn FnOnce(Option<String>, Option<String>) + Send>>> = Mutex::new(BTreeMap::new());
static PICKS: Mutex<BTreeMap<i64, std::sync::mpsc::Sender<Option<Vec<PathBuf>>>>> = Mutex::new(BTreeMap::new());

fn string(env: &mut JNIEnv, s: &JString) -> Option<String> {
    if s.is_null() {
        return None;
    }
    env.get_string(s).ok().map(Into::into)
}

// ---- Media: souvlaki's Android backend (vendor/souvlaki/src/platform/android) hands its
// updates here, and the notification's buttons go back to it.

fn media(update: souvlaki::AndroidUpdate) {
    use souvlaki::AndroidUpdate;
    let ms = |d: std::time::Duration| d.as_millis() as jlong;
    // A metadata update leaves the play state alone (state -1), and the other way round.
    let (title, artist, album, cover, duration, state, position) = match update {
        AndroidUpdate::Metadata { title, artist, album, cover, duration } => (Some(title), Some(artist), album, cover, duration.map_or(0, ms), -1, 0),
        AndroidUpdate::Playback { state, position } => (None, None, None, None, 0, state, ms(position)),
    };
    with(|env, context, class| {
        let s = |v: Option<String>| -> jni::errors::Result<JObject> { v.map_or(Ok(JObject::null()), |v| env.new_string(v).map(Into::into)) };
        let (title, artist, album, cover) = (s(title)?, s(artist)?, s(album)?, s(cover)?);
        env.call_static_method(
            class,
            "media",
            "(Landroid/content/Context;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;JIJ)V",
            &[
                JValue::Object(context),
                JValue::Object(&title),
                JValue::Object(&artist),
                JValue::Object(&album),
                JValue::Object(&cover),
                JValue::Long(duration),
                JValue::Int(state),
                JValue::Long(position),
            ],
        )?;
        Ok(())
    });
}

extern "system" fn media_command(_env: JNIEnv, _class: JClass, cmd: jint, arg: jlong) {
    souvlaki::dispatch(cmd, arg);
}

// ---- Sign-in (src/login.rs on Android).

/// Opens LoginActivity at `start`; `done` gets the cookie, or an error, or neither when
/// the person backed out.
pub fn sign_in(title: &str, start: &str, home: &str, cookie: &str, whole_header: bool, done: impl FnOnce(Option<String>, Option<String>) + Send + 'static) {
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    LOGINS.lock().unwrap().insert(id, Box::new(done));
    let opened = with(|env, _, class| {
        let (title, start, home, cookie) = (env.new_string(title)?, env.new_string(start)?, env.new_string(home)?, env.new_string(cookie)?);
        env.call_static_method(
            class,
            "login",
            "(JLjava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Z)V",
            &[
                JValue::Long(id),
                JValue::Object(&title),
                JValue::Object(&start),
                JValue::Object(&home),
                JValue::Object(&cookie),
                JValue::Bool(whole_header.into()),
            ],
        )?;
        Ok(())
    });
    if opened.is_none()
        && let Some(done) = LOGINS.lock().unwrap().remove(&id)
    {
        done(None, Some("could not open the sign-in screen".into()));
    }
}

extern "system" fn login_done(mut env: JNIEnv, _class: JClass, id: jlong, cookie: JString, error: JString) {
    let (cookie, error) = (string(&mut env, &cookie), string(&mut env, &error));
    if let Some(done) = LOGINS.lock().unwrap().remove(&id) {
        // Off the UI thread: what it does next (saving the account) may block.
        std::thread::spawn(move || done(cookie, error));
    }
}

// ---- File pickers (android/stubs/rfd.rs).

/// Shows the system picker and waits for it. `kind`: 0 one file, 1 several, 2 a folder.
pub fn pick(kind: i32, mime_types: &[&str]) -> Option<Vec<PathBuf>> {
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    let (tx, rx) = std::sync::mpsc::channel();
    PICKS.lock().unwrap().insert(id, tx);
    with(|env, _, class| {
        let array = env.new_object_array(mime_types.len() as i32, "java/lang/String", JObject::null())?;
        for (i, m) in mime_types.iter().enumerate() {
            let m = env.new_string(m)?;
            env.set_object_array_element(&array, i as i32, m)?;
        }
        env.call_static_method(
            class,
            "pick",
            "(JI[Ljava/lang/String;)V",
            &[JValue::Long(id), JValue::Int(kind), JValue::Object(&array)],
        )?;
        Ok(())
    })
    .or_else(|| {
        PICKS.lock().unwrap().remove(&id);
        None
    })?;
    rx.recv().ok().flatten()
}

extern "system" fn picked(mut env: JNIEnv, _class: JClass, id: jlong, paths: JObjectArray) {
    let list = (!paths.is_null()).then(|| {
        let n = env.get_array_length(&paths).unwrap_or(0);
        (0..n)
            .filter_map(|i| {
                let s = JString::from(env.get_object_array_element(&paths, i).ok()?);
                string(&mut env, &s).map(PathBuf::from)
            })
            .collect::<Vec<_>>()
    });
    if let Some(tx) = PICKS.lock().unwrap().remove(&id) {
        let _ = tx.send(list);
    }
}

/// The system bars' room at the window's edges, in pixels: left, top, right, bottom; then the keyboard's.
static INSETS: [AtomicI32; 5] = [const { AtomicI32::new(0) }; 5];

extern "system" fn insets_changed(_env: JNIEnv, _class: JClass, left: jint, top: jint, right: jint, bottom: jint, keyboard: jint) {
    for (to, v) in INSETS.iter().zip([left, top, right, bottom, keyboard]) {
        to.store(v, Ordering::Relaxed);
    }
    if let Some(ctx) = CTX.get() {
        ctx.request_repaint();
    }
}

/// The app's egui context, to draw again when the insets change.
static CTX: OnceLock<egui::Context> = OnceLock::new();

/// The room the system bars and the keyboard take, in points, for egui to keep its content clear of.
pub fn safe_area(ctx: &egui::Context) -> egui::SafeAreaInsets {
    let ppp = ctx.pixels_per_point();
    CTX.get_or_init(|| ctx.clone());
    let [l, t, r, b, k] = INSETS.each_ref().map(|v| v.load(Ordering::Relaxed) as f32 / ppp);
    egui::SafeAreaInsets(egui::epaint::MarginF32 { left: l, right: r, top: t, bottom: b.max(k) })
}

/// The keyboard is up.
pub fn keyboard_up() -> bool {
    INSETS[4].load(Ordering::Relaxed) > INSETS[3].load(Ordering::Relaxed)
}

/// Sends the app to the background, as Back on an app's first screen does.
pub fn to_background() {
    with(|env, _, bridge| env.call_static_method(bridge, "toBackground", "()V", &[]).map(drop));
}

/// Settings › App icon: the launcher shows `id`'s icon. Whether it changed.
pub fn set_icon(id: &str) -> bool {
    with(|env, ctx, bridge| {
        let id = env.new_string(id)?;
        env.call_static_method(bridge, "setIcon", "(Landroid/content/Context;Ljava/lang/String;)Z", &[JValue::Object(ctx), JValue::Object(&id)])?.z()
    })
    .unwrap_or(false)
}

/// Asks for the display's top refresh rate for the app's window. Samsung's adaptive rate
/// otherwise drops from 120 to 60 Hz the moment a finger lifts, halfway through a flick.
/// It's a vote, counted only while the app draws: with nothing moving the display still
/// slows. Once per window; `ANativeWindow_setFrameRate` is Android 11's, so it's looked up
/// rather than linked, and older ones go without.
pub fn vote_frame_rate() {
    use std::sync::atomic::AtomicUsize;
    type SetFrameRate = unsafe extern "C" fn(*mut std::ffi::c_void, f32, i8) -> i32;
    static VOTED: AtomicUsize = AtomicUsize::new(0);
    static SET: OnceLock<Option<SetFrameRate>> = OnceLock::new();
    let Some(window) = super::app().and_then(|a| a.native_window()) else { return };
    let ptr = window.ptr().as_ptr();
    if VOTED.swap(ptr as usize, Ordering::Relaxed) == ptr as usize {
        return;
    }
    let set = SET.get_or_init(|| {
        // SAFETY: a system library and a symbol of the type above, looked up once.
        unsafe {
            let lib = libc::dlopen(c"libnativewindow.so".as_ptr(), libc::RTLD_NOW);
            let sym = if lib.is_null() { std::ptr::null_mut() } else { libc::dlsym(lib, c"ANativeWindow_setFrameRate".as_ptr()) };
            (!sym.is_null()).then(|| std::mem::transmute::<*mut libc::c_void, SetFrameRate>(sym))
        }
    });
    if let Some(set) = set {
        // SAFETY: `window` holds a reference to the window for the call. 0 is
        // ANATIVEWINDOW_FRAME_RATE_COMPATIBILITY_DEFAULT: the app draws at this rate.
        let err = unsafe { set(ptr.cast(), 120.0, 0) };
        log::info!("display: asked for 120 Hz ({err})");
    }
}
