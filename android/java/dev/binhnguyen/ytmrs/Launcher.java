package dev.binhnguyen.ytmrs;

import android.app.Activity;
import android.content.Intent;
import android.os.Bundle;

/** What the launcher's entries (one per app icon) open: MainActivity, then itself gone.
 *  Changing the icon turns the entry the app was opened through off, and Android removes
 *  the task that entry started, and MainActivity can't be started again in the same
 *  process: so this runs in a task of its own (the manifest's empty taskAffinity) and
 *  MainActivity in another. */
public class Launcher extends Activity {
    @Override
    protected void onCreate(Bundle saved) {
        super.onCreate(saved);
        startActivity(new Intent(this, MainActivity.class).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK));
        finish();
    }
}
