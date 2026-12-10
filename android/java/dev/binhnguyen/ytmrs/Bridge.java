package dev.binhnguyen.ytmrs;

import android.app.Activity;
import android.content.Context;
import android.content.Intent;

/** What Rust calls (android/bridge.rs), and the native methods it registers to hear back. */
public final class Bridge {
    private Bridge() {}

    /** Media buttons, from the notification, lock screen and headsets. */
    static native void mediaCommand(int cmd, long arg);
    /** A sign-in ended: cookie, or error, or both null when it was cancelled. */
    static native void loginDone(long id, String cookie, String error);
    /** A pick ended: the picked files' paths, or null when it was cancelled. */
    static native void picked(long id, String[] paths);
    /** The system bars' room at the window's edges, and the keyboard's at the bottom, in pixels. */
    static native void insetsChanged(int left, int top, int right, int bottom, int keyboard);

    /** The last insets, for Rust to read once it's registered the natives. */
    static volatile int[] insets = new int[5];

    /** Back on the first screen: to the background, the app still running. */
    public static void toBackground() {
        Activity activity = MainActivity.current;
        if (activity != null) activity.runOnUiThread(() -> activity.moveTaskToBack(true));
    }

    /** The icons of Settings › App icon: each a launcher entry, `.Icon_<id>`, in the manifest. */
    static final String[] ICONS = {"classic", "official", "smilering", "gear", "wave", "vinyl", "lyrics", "duet", "kawarp", "fluent"};

    /** Turns on the launcher entry with icon `id` and off the rest; whether anything changed.
     *  The new one first, so the app always has one. */
    public static boolean setIcon(Context ctx, String id) {
        android.content.pm.PackageManager pm = ctx.getPackageManager();
        boolean changed = false;
        for (int pass = 0; pass < 2; pass++) {
            for (String icon : ICONS) {
                boolean on = icon.equals(id);
                if (on != (pass == 0)) continue;
                android.content.ComponentName c = new android.content.ComponentName(ctx, "dev.binhnguyen.ytmrs.Icon_" + icon);
                int state = pm.getComponentEnabledSetting(c);
                boolean now = state == android.content.pm.PackageManager.COMPONENT_ENABLED_STATE_DEFAULT ? icon.equals("classic") : state == android.content.pm.PackageManager.COMPONENT_ENABLED_STATE_ENABLED;
                if (now == on) continue;
                pm.setComponentEnabledSetting(c, on ? android.content.pm.PackageManager.COMPONENT_ENABLED_STATE_ENABLED : android.content.pm.PackageManager.COMPONENT_ENABLED_STATE_DISABLED, android.content.pm.PackageManager.DONT_KILL_APP);
                changed = true;
            }
        }
        return changed;
    }

    static void setInsets(int left, int top, int right, int bottom, int keyboard) {
        insets = new int[] {left, top, right, bottom, keyboard};
        try {
            insetsChanged(left, top, right, bottom, keyboard);
        } catch (UnsatisfiedLinkError e) {
            // Rust hasn't registered it yet: it reads `insets` when it does.
        }
    }

    static final int PLAY = 0, PAUSE = 1, TOGGLE = 2, NEXT = 3, PREVIOUS = 4, STOP = 5, SEEK_TO = 6, RAISE = 7;

    /** state: 0 stopped, 1 paused, 2 playing. */
    public static void media(Context ctx, String title, String artist, String album, String art, long durationMs, int state, long positionMs) {
        PlaybackService.update(ctx.getApplicationContext(), title, artist, album, art, durationMs, state, positionMs);
    }

    public static void login(long id, String title, String start, String home, String cookie, boolean wholeHeader) {
        Activity activity = MainActivity.current;
        if (activity == null) {
            loginDone(id, null, "the app has no window");
            return;
        }
        Intent i = new Intent(activity, LoginActivity.class)
                .putExtra("id", id).putExtra("title", title).putExtra("start", start)
                .putExtra("home", home).putExtra("cookie", cookie).putExtra("whole", wholeHeader);
        activity.runOnUiThread(() -> activity.startActivity(i));
    }

    /** kind: 0 one file, 1 several files, 2 a folder. */
    public static void pick(long id, int kind, String[] mimeTypes) {
        MainActivity activity = MainActivity.current;
        if (activity == null) {
            picked(id, null);
            return;
        }
        activity.runOnUiThread(() -> activity.pick(id, kind, mimeTypes));
    }
}
