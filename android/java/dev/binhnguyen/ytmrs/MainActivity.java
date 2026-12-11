package dev.binhnguyen.ytmrs;

import android.app.NativeActivity;
import android.content.Intent;
import android.database.Cursor;
import android.net.Uri;
import android.os.Environment;
import android.provider.DocumentsContract;
import android.provider.OpenableColumns;
import android.view.WindowInsets;

import java.io.File;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.io.OutputStream;
import java.util.ArrayList;
import java.util.List;

/** NativeActivity (it loads libytm_rs.so) plus what needs an Activity: the system file picker. */
public class MainActivity extends NativeActivity {
    private static final int PICK = 1;
    /** The activity on screen, for what Rust opens (its context is the Application). */
    static volatile MainActivity current;
    /** Whether this process has run the app: it can't again in another activity (Restart). */
    private static boolean ran;
    private long pickId;
    private int pickKind;

    @Override
    protected void onCreate(android.os.Bundle state) {
        if (ran) {
            Restart.from(this);
            return;
        }
        ran = true;
        current = this;
        super.onCreate(state);
        // The app draws under the system bars: egui keeps its content clear of them, and of the keyboard.
        getWindow().getDecorView().setOnApplyWindowInsetsListener((v, in) -> {
            if (android.os.Build.VERSION.SDK_INT >= 30) {
                android.graphics.Insets bars = in.getInsets(WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout());
                android.graphics.Insets ime = in.getInsets(WindowInsets.Type.ime());
                Bridge.setInsets(bars.left, bars.top, bars.right, bars.bottom, ime.bottom);
            } else {
                Bridge.setInsets(in.getSystemWindowInsetLeft(), in.getSystemWindowInsetTop(), in.getSystemWindowInsetRight(), in.getStableInsetBottom(), in.getSystemWindowInsetBottom());
            }
            return v.onApplyWindowInsets(in);
        });
    }

    @Override
    protected void onDestroy() {
        if (current == this) current = null;
        super.onDestroy();
    }

    void pick(long id, int kind, String[] mimeTypes) {
        pickId = id;
        pickKind = kind;
        Intent i;
        if (kind == 2) {
            i = new Intent(Intent.ACTION_OPEN_DOCUMENT_TREE);
        } else {
            i = new Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("*/*");
            if (mimeTypes != null && mimeTypes.length > 0) i.putExtra(Intent.EXTRA_MIME_TYPES, mimeTypes);
            i.putExtra(Intent.EXTRA_ALLOW_MULTIPLE, kind == 1);
        }
        try {
            startActivityForResult(i, PICK);
        } catch (Exception e) {
            Bridge.picked(id, null);
        }
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        if (requestCode != PICK) return;
        long id = pickId;
        if (resultCode != RESULT_OK || data == null) {
            Bridge.picked(id, null);
            return;
        }
        if (pickKind == 2) {
            String path = treePath(data.getData());
            Bridge.picked(id, path == null ? null : new String[] {path});
            return;
        }
        List<Uri> uris = new ArrayList<>();
        if (data.getClipData() != null) {
            for (int n = 0; n < data.getClipData().getItemCount(); n++) uris.add(data.getClipData().getItemAt(n).getUri());
        } else if (data.getData() != null) {
            uris.add(data.getData());
        }
        // The app reads files by path: copy each one out of its provider, off the UI thread.
        new Thread(() -> {
            List<String> paths = new ArrayList<>();
            File dir = new File(getCacheDir(), "picked");
            dir.mkdirs();
            for (Uri uri : uris) {
                File out = new File(dir, displayName(uri));
                try (InputStream in = getContentResolver().openInputStream(uri); OutputStream os = new FileOutputStream(out)) {
                    byte[] buf = new byte[64 * 1024];
                    for (int r; (r = in.read(buf)) > 0; ) os.write(buf, 0, r);
                    paths.add(out.getAbsolutePath());
                } catch (Exception e) {
                    // One that can't be read is left out, as a desktop picker can't pick it.
                }
            }
            Bridge.picked(id, paths.isEmpty() ? null : paths.toArray(new String[0]));
        }, "picker-copy").start();
    }

    private String displayName(Uri uri) {
        try (Cursor c = getContentResolver().query(uri, new String[] {OpenableColumns.DISPLAY_NAME}, null, null, null)) {
            if (c != null && c.moveToFirst() && c.getString(0) != null) return c.getString(0).replace('/', '_');
        } catch (Exception ignored) {
        }
        return "picked-" + System.nanoTime();
    }

    /** A picked folder as a path: "primary:Music/x" is internal storage, "<id>:x" a card. */
    private static String treePath(Uri tree) {
        if (tree == null) return null;
        String doc = DocumentsContract.getTreeDocumentId(tree);
        int colon = doc.indexOf(':');
        if (colon < 0) return null;
        String volume = doc.substring(0, colon), rel = doc.substring(colon + 1);
        String root = volume.equals("primary") ? Environment.getExternalStorageDirectory().getPath() : "/storage/" + volume;
        return rel.isEmpty() ? root : root + "/" + rel;
    }
}
