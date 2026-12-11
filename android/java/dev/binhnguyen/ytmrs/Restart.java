package dev.binhnguyen.ytmrs;

import android.app.Activity;
import android.content.Intent;
import android.os.Bundle;

/** Opens the app again in a fresh process, from a process of its own (the manifest's
 *  ":restart"). The app is bound to the activity that started it (android/entry.rs): once
 *  that one is gone (removed from Recents while the music played on, or replaced after an
 *  update) a new MainActivity in the same process would sit on its splash screen. So that
 *  MainActivity sends here and its process ends, and this opens MainActivity anew. */
public class Restart extends Activity {
    /** From a MainActivity that can't run in its process: open the app again, then end it. */
    static void from(Activity a) {
        a.startActivity(new Intent(a, Restart.class)
                .putExtra("pid", android.os.Process.myPid())
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK));
        Runtime.getRuntime().exit(0);
    }

    @Override
    protected void onCreate(Bundle saved) {
        super.onCreate(saved);
        // Already ending on its own; this makes sure it's gone before the app opens again.
        android.os.Process.killProcess(getIntent().getIntExtra("pid", -1));
        startActivity(new Intent(this, MainActivity.class).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_ACTIVITY_CLEAR_TASK));
        finish();
        Runtime.getRuntime().exit(0);
    }
}
