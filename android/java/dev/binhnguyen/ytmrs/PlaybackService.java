package dev.binhnguyen.ytmrs;

import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.app.Service;
import android.content.Context;
import android.content.Intent;
import android.content.pm.ServiceInfo;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.graphics.drawable.Icon;
import android.media.MediaMetadata;
import android.media.session.MediaSession;
import android.media.session.PlaybackState;
import android.os.Build;
import android.os.Handler;
import android.os.IBinder;
import android.os.Looper;

import java.io.InputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.util.Objects;

/**
 * Keeps the app alive while it plays in the background (a foreground service of type
 * mediaPlayback), and shows the song in the notification shade and on the lock screen
 * through a MediaSession, whose buttons go back to the player (Bridge.mediaCommand).
 */
public class PlaybackService extends Service {
    private static final String CHANNEL = "playback";
    private static final int ID = 1;
    private static final Handler MAIN = new Handler(Looper.getMainLooper());

    private static MediaSession session;
    private static PlaybackService running;
    private static String title = "", artist = "", album, art;
    private static long durationMs, positionMs;
    private static int state;
    private static Bitmap artBitmap;
    private static String artLoaded;

    static void update(Context ctx, String t, String a, String al, String cover, long dur, int st, long pos) {
        MAIN.post(() -> {
            ensureSession(ctx);
            if (t != null) {
                title = t;
                artist = a == null ? "" : a;
                album = al;
                durationMs = dur;
                if (!Objects.equals(cover, art)) {
                    art = cover;
                    artBitmap = null;
                    loadArt(ctx, cover);
                }
                publishMetadata();
            }
            if (st >= 0) {
                state = st;
                positionMs = pos;
                publishState();
            }
            if (state == 2 && running == null) {
                ctx.startForegroundService(new Intent(ctx, PlaybackService.class));
            } else if (running != null) {
                running.refresh();
            }
        });
    }

    private static void ensureSession(Context ctx) {
        if (session != null) return;
        session = new MediaSession(ctx, "ytm-rs");
        session.setCallback(new MediaSession.Callback() {
            @Override public void onPlay() { Bridge.mediaCommand(Bridge.PLAY, 0); }
            @Override public void onPause() { Bridge.mediaCommand(Bridge.PAUSE, 0); }
            @Override public void onSkipToNext() { Bridge.mediaCommand(Bridge.NEXT, 0); }
            @Override public void onSkipToPrevious() { Bridge.mediaCommand(Bridge.PREVIOUS, 0); }
            @Override public void onStop() { Bridge.mediaCommand(Bridge.STOP, 0); }
            @Override public void onSeekTo(long pos) { Bridge.mediaCommand(Bridge.SEEK_TO, pos); }
        });
        session.setSessionActivity(openApp(ctx));
        session.setActive(true);
    }

    private static void publishMetadata() {
        MediaMetadata.Builder m = new MediaMetadata.Builder()
                .putString(MediaMetadata.METADATA_KEY_TITLE, title)
                .putString(MediaMetadata.METADATA_KEY_ARTIST, artist)
                .putLong(MediaMetadata.METADATA_KEY_DURATION, durationMs);
        if (album != null) m.putString(MediaMetadata.METADATA_KEY_ALBUM, album);
        if (artBitmap != null) m.putBitmap(MediaMetadata.METADATA_KEY_ALBUM_ART, artBitmap);
        session.setMetadata(m.build());
    }

    private static void publishState() {
        int s = state == 2 ? PlaybackState.STATE_PLAYING : state == 1 ? PlaybackState.STATE_PAUSED : PlaybackState.STATE_STOPPED;
        session.setPlaybackState(new PlaybackState.Builder()
                .setActions(PlaybackState.ACTION_PLAY | PlaybackState.ACTION_PAUSE | PlaybackState.ACTION_PLAY_PAUSE
                        | PlaybackState.ACTION_SKIP_TO_NEXT | PlaybackState.ACTION_SKIP_TO_PREVIOUS
                        | PlaybackState.ACTION_SEEK_TO | PlaybackState.ACTION_STOP)
                .setState(s, positionMs, state == 2 ? 1f : 0f)
                .build());
    }

    /** The cover, fetched off the main thread; a newer song's wins. */
    private static void loadArt(Context ctx, String url) {
        if (url == null) return;
        new Thread(() -> {
            Bitmap b = null;
            try {
                if (url.startsWith("http")) {
                    HttpURLConnection c = (HttpURLConnection) new URL(url).openConnection();
                    c.setConnectTimeout(10_000);
                    c.setReadTimeout(10_000);
                    try (InputStream in = c.getInputStream()) {
                        b = BitmapFactory.decodeStream(in);
                    }
                } else {
                    b = BitmapFactory.decodeFile(url.replaceFirst("^file://", ""));
                }
            } catch (Exception ignored) {
            }
            Bitmap loaded = b;
            MAIN.post(() -> {
                if (!Objects.equals(url, art) || session == null) return;
                artBitmap = loaded;
                publishMetadata();
                if (running != null) running.refresh();
            });
        }, "notification-art").start();
    }

    private static PendingIntent openApp(Context ctx) {
        Intent i = new Intent(ctx, MainActivity.class).setFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_ACTIVITY_SINGLE_TOP);
        return PendingIntent.getActivity(ctx, 0, i, PendingIntent.FLAG_IMMUTABLE | PendingIntent.FLAG_UPDATE_CURRENT);
    }

    private PendingIntent action(String name, int code) {
        Intent i = new Intent(this, PlaybackService.class).setAction(name);
        return PendingIntent.getForegroundService(this, code, i, PendingIntent.FLAG_IMMUTABLE | PendingIntent.FLAG_UPDATE_CURRENT);
    }

    private Notification.Action button(int icon, String label, String name, int code) {
        return new Notification.Action.Builder(Icon.createWithResource(this, icon), label, action(name, code)).build();
    }

    private Notification build() {
        boolean playing = state == 2;
        Notification.Builder b = new Notification.Builder(this, CHANNEL)
                .setSmallIcon(android.R.drawable.ic_media_play)
                .setContentTitle(title)
                .setContentText(artist)
                .setLargeIcon(artBitmap)
                .setContentIntent(openApp(this))
                .setDeleteIntent(action("stop", 4))
                .setVisibility(Notification.VISIBILITY_PUBLIC)
                .setOngoing(playing)
                .addAction(button(android.R.drawable.ic_media_previous, "Previous", "prev", 1))
                .addAction(button(playing ? android.R.drawable.ic_media_pause : android.R.drawable.ic_media_play, playing ? "Pause" : "Play", "toggle", 2))
                .addAction(button(android.R.drawable.ic_media_next, "Next", "next", 3))
                .setStyle(new Notification.MediaStyle().setMediaSession(session.getSessionToken()).setShowActionsInCompactView(0, 1, 2));
        return b.build();
    }

    private void refresh() {
        if (state == 0) {
            stopForeground(STOP_FOREGROUND_REMOVE);
            stopSelf();
            return;
        }
        startForeground(ID, build(), ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PLAYBACK);
        // Paused: the notification stays but can be swiped away, and Android may stop the app.
        if (state != 2) stopForeground(STOP_FOREGROUND_DETACH);
    }

    @Override
    public void onCreate() {
        super.onCreate();
        getSystemService(NotificationManager.class).createNotificationChannel(
                new NotificationChannel(CHANNEL, "Playback", NotificationManager.IMPORTANCE_LOW));
        ensureSession(this);
        running = this;
    }

    @Override
    public int onStartCommand(Intent intent, int flags, int startId) {
        // Within 5 s of a start by startForegroundService, whatever the intent.
        startForeground(ID, build(), ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PLAYBACK);
        String a = intent == null ? null : intent.getAction();
        if ("prev".equals(a)) Bridge.mediaCommand(Bridge.PREVIOUS, 0);
        else if ("toggle".equals(a)) Bridge.mediaCommand(Bridge.TOGGLE, 0);
        else if ("next".equals(a)) Bridge.mediaCommand(Bridge.NEXT, 0);
        else if ("stop".equals(a)) {
            // The paused notification swiped away: nothing left to keep alive.
            stopForeground(STOP_FOREGROUND_REMOVE);
            stopSelf();
            return START_NOT_STICKY;
        }
        refresh();
        return START_NOT_STICKY;
    }

    @Override
    public void onDestroy() {
        running = null;
        super.onDestroy();
    }

    @Override
    public IBinder onBind(Intent intent) {
        return null;
    }
}
