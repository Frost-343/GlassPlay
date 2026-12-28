package com.frost343.spotifyglass;

import android.app.Notification;
import android.content.ComponentName;
import android.content.Context;
import android.content.Intent;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.graphics.Canvas;
import android.graphics.drawable.BitmapDrawable;
import android.graphics.drawable.Drawable;
import android.graphics.drawable.Icon;
import android.media.MediaMetadata;
import android.media.session.MediaController;
import android.media.session.MediaSessionManager;
import android.media.session.PlaybackState;
import android.net.Uri;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.service.notification.NotificationListenerService;
import android.service.notification.StatusBarNotification;

import java.io.InputStream;
import java.util.List;

/**
 * Event-driven Spotify media listener using Android MediaSessionManager + NotificationListenerService.
 * Works immediately from any app Context (e.g. OverlayService) as long as notification access is granted,
 * even if MIUI delays rebinding the NotificationListenerService after an APK update.
 */
public class MediaListenerService extends NotificationListenerService {
    public interface StateListener {
        void onMediaStateChanged(MediaState state);
    }

    private static final Handler MAIN_HANDLER = new Handler(Looper.getMainLooper());

    private static volatile StateListener listener;
    private static volatile MediaState lastState = MediaState.idle();
    private static volatile Context appContext;
    private static volatile MediaListenerService activeService;

    private static MediaSessionManager sessionManager;
    private static MediaController spotifyController;
    private static ComponentName componentName;
    private static boolean sessionsRegistered = false;

    private static String cachedTrackKey = "";
    private static Bitmap cachedArt = null;
    private static Bitmap notifArtCache = null;
    private static int cachedAccent1 = ColorExtractor.DEFAULT_ACCENT1;
    private static int cachedAccent2 = ColorExtractor.DEFAULT_ACCENT2;
    private static int artRetryCount = 0;

    private static final Runnable ART_RETRY_TASK = () -> {
        if (spotifyController != null && cachedArt == null && artRetryCount < 3) {
            artRetryCount++;
            publishCurrentState();
        }
    };

    private static final MediaSessionManager.OnActiveSessionsChangedListener SESSIONS_LISTENER =
            MediaListenerService::attachToSpotifySession;

    private static final MediaController.Callback CONTROLLER_CALLBACK = new MediaController.Callback() {
        @Override
        public void onMetadataChanged(MediaMetadata metadata) {
            publishCurrentState();
        }

        @Override
        public void onPlaybackStateChanged(PlaybackState state) {
            publishCurrentState();
        }

        @Override
        public void onSessionDestroyed() {
            detachSpotifyController();
            publishCurrentState();
            refreshSessionsInternal();
        }
    };

    public static void ensureAttached(Context ctx) {
        if (ctx == null) return;
        final Context appCtx = ctx.getApplicationContext();
        appContext = appCtx;
        MAIN_HANDLER.post(() -> {
            if (componentName == null) {
                componentName = new ComponentName(appCtx, MediaListenerService.class);
            }
            if (sessionManager == null) {
                sessionManager = (MediaSessionManager) appCtx.getSystemService(Context.MEDIA_SESSION_SERVICE);
            }
            try {
                NotificationListenerService.requestRebind(componentName);
            } catch (Throwable ignored) {}
            registerSessionsListenerInternal();
            refreshSessionsInternal();
        });
    }

    public static void setStateListener(StateListener l) {
        listener = l;
        if (l != null) {
            l.onMediaStateChanged(lastState);
        }
    }

    public static MediaState getLastState() {
        return lastState;
    }

    public static void requestRefresh() {
        MAIN_HANDLER.post(() -> {
            registerSessionsListenerInternal();
            refreshSessionsInternal();
        });
    }

    public static void playPause() {
        MediaController c = spotifyController;
        if (c == null) {
            refreshSessionsInternal();
            c = spotifyController;
        }
        if (c == null) return;
        PlaybackState ps = c.getPlaybackState();
        if (ps != null && ps.getState() == PlaybackState.STATE_PLAYING) {
            c.getTransportControls().pause();
        } else {
            c.getTransportControls().play();
        }
    }

    public static void next() {
        MediaController c = spotifyController;
        if (c != null) {
            c.getTransportControls().skipToNext();
        }
    }

    public static void prev() {
        MediaController c = spotifyController;
        if (c != null) {
            c.getTransportControls().skipToPrevious();
        }
    }

    public static void seekTo(long ms) {
        MediaController c = spotifyController;
        if (c != null) {
            c.getTransportControls().seekTo(Math.max(0L, ms));
        }
    }

    private static boolean isSupportedMusicPackage(String pkg) {
        if (pkg == null) return false;
        String lower = pkg.toLowerCase();
        return lower.contains("spotify")
                || lower.contains("youtube.music")
                || lower.contains("ytmusic");
    }

    public static void openSpotify(Context ctx) {
        String[] pkgs = new String[]{
                "com.spotify.music",
                "com.spotify.lite",
                "com.google.android.apps.youtube.music",
                "app.rvx.android.apps.youtube.music",
                "app.revanced.android.apps.youtube.music"
        };
        for (String pkg : pkgs) {
            try {
                Intent launch = ctx.getPackageManager().getLaunchIntentForPackage(pkg);
                if (launch != null) {
                    launch.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
                    ctx.startActivity(launch);
                    return;
                }
            } catch (Exception ignored) {}
        }
    }

    @Override
    public void onCreate() {
        super.onCreate();
        activeService = this;
        appContext = getApplicationContext();
        ensureAttached(this);
    }

    @Override
    public void onListenerConnected() {
        super.onListenerConnected();
        activeService = this;
        appContext = getApplicationContext();
        ensureAttached(this);
    }

    @Override
    public void onNotificationPosted(StatusBarNotification sbn) {
        if (sbn != null && isSupportedMusicPackage(sbn.getPackageName())) {
            Bitmap fromNotif = extractArtFromNotification(sbn);
            if (fromNotif != null) {
                notifArtCache = fromNotif;
            }
            requestRefresh();
        }
    }

    @Override
    public void onDestroy() {
        if (activeService == this) {
            activeService = null;
        }
        super.onDestroy();
    }

    private static void registerSessionsListenerInternal() {
        if (sessionManager == null || componentName == null) return;
        try {
            if (sessionsRegistered) {
                sessionManager.removeOnActiveSessionsChangedListener(SESSIONS_LISTENER);
                sessionsRegistered = false;
            }
            sessionManager.addOnActiveSessionsChangedListener(SESSIONS_LISTENER, componentName, MAIN_HANDLER);
            sessionsRegistered = true;
        } catch (SecurityException ignored) {
            sessionsRegistered = false;
        }
    }

    private static void refreshSessionsInternal() {
        if (sessionManager == null || componentName == null) return;
        try {
            List<MediaController> controllers = sessionManager.getActiveSessions(componentName);
            attachToSpotifySession(controllers);
        } catch (SecurityException ignored) {
            detachSpotifyController();
            publishCurrentState();
        }
    }

    private static void attachToSpotifySession(List<MediaController> controllers) {
        MediaController found = null;
        if (controllers != null) {
            for (MediaController mc : controllers) {
                if (mc != null && isSupportedMusicPackage(mc.getPackageName())) {
                    PlaybackState ps = mc.getPlaybackState();
                    boolean playing = ps != null && ps.getState() == PlaybackState.STATE_PLAYING;
                    if (playing) {
                        found = mc;
                        break;
                    }
                    if (found == null) {
                        found = mc;
                    }
                }
            }
        }

        if (found == spotifyController) {
            publishCurrentState();
            return;
        }

        detachSpotifyController();
        spotifyController = found;
        if (spotifyController != null) {
            try {
                spotifyController.registerCallback(CONTROLLER_CALLBACK, MAIN_HANDLER);
            } catch (Exception ignored) {}
        }
        publishCurrentState();
    }

    private static void detachSpotifyController() {
        if (spotifyController != null) {
            try {
                spotifyController.unregisterCallback(CONTROLLER_CALLBACK);
            } catch (Exception ignored) {}
            spotifyController = null;
        }
    }

    private static void publishCurrentState() {
        MediaState next;
        if (spotifyController == null) {
            cachedTrackKey = "";
            cachedArt = null;
            cachedAccent1 = ColorExtractor.DEFAULT_ACCENT1;
            cachedAccent2 = ColorExtractor.DEFAULT_ACCENT2;
            next = MediaState.idle();
        } else {
            MediaMetadata meta = null;
            PlaybackState ps = null;
            try {
                meta = spotifyController.getMetadata();
                ps = spotifyController.getPlaybackState();
            } catch (Exception ignored) {}

            String title = meta != null ? safeStr(meta.getString(MediaMetadata.METADATA_KEY_TITLE)) : "";
            String artist = meta != null ? safeStr(meta.getString(MediaMetadata.METADATA_KEY_ARTIST)) : "";
            if (artist.isEmpty() && meta != null) {
                artist = safeStr(meta.getString(MediaMetadata.METADATA_KEY_ALBUM_ARTIST));
            }
            long durationMs = meta != null ? Math.max(0L, meta.getLong(MediaMetadata.METADATA_KEY_DURATION)) : 0L;

            boolean playing = ps != null && ps.getState() == PlaybackState.STATE_PLAYING;
            boolean paused = ps != null && ps.getState() == PlaybackState.STATE_PAUSED;
            long posMs = 0L;
            long syncTime = SystemClock.elapsedRealtime();
            if (ps != null) {
                posMs = Math.max(0L, ps.getPosition());
                long lastUpdate = ps.getLastPositionUpdateTime();
                if (lastUpdate > 0L) {
                    syncTime = lastUpdate;
                }
            }

            String trackKey = title + "|" + artist + "|" + durationMs;
            boolean trackChanged = !trackKey.equals(cachedTrackKey);
            if (trackChanged) {
                artRetryCount = 0;
                MAIN_HANDLER.removeCallbacks(ART_RETRY_TASK);
            }
            if (trackChanged || cachedArt == null) {
                Bitmap art = extractScaledArt(meta);
                if (art != null || trackChanged) {
                    cachedArt = art;
                    if (cachedArt != null) {
                        int[] pal = ColorExtractor.extractDualPalette(cachedArt);
                        cachedAccent1 = pal[0];
                        cachedAccent2 = pal[1];
                        MAIN_HANDLER.removeCallbacks(ART_RETRY_TASK);
                    } else {
                        cachedAccent1 = ColorExtractor.DEFAULT_ACCENT1;
                        cachedAccent2 = ColorExtractor.DEFAULT_ACCENT2;
                    }
                }
                cachedTrackKey = trackKey;
            }

            boolean connected = !title.isEmpty() || playing || paused;
            if (connected && cachedArt == null && artRetryCount < 3) {
                MAIN_HANDLER.removeCallbacks(ART_RETRY_TASK);
                MAIN_HANDLER.postDelayed(ART_RETRY_TASK, artRetryCount == 0 ? 350L : 1000L);
            }
            next = new MediaState(
                    connected,
                    title,
                    artist,
                    playing,
                    posMs,
                    durationMs,
                    syncTime,
                    trackKey,
                    cachedArt,
                    cachedAccent1,
                    cachedAccent2
            );
        }

        lastState = next;
        StateListener l = listener;
        if (l != null) {
            MAIN_HANDLER.post(() -> l.onMediaStateChanged(next));
        }
    }

    private static Bitmap extractScaledArt(MediaMetadata meta) {
        // 1. Direct inline Bitmap from MediaMetadata
        if (meta != null) {
            Bitmap raw = meta.getBitmap(MediaMetadata.METADATA_KEY_ALBUM_ART);
            if (raw == null) raw = meta.getBitmap(MediaMetadata.METADATA_KEY_ART);
            if (raw == null) raw = meta.getBitmap(MediaMetadata.METADATA_KEY_DISPLAY_ICON);
            Bitmap scaled = scaleToTarget(raw);
            if (scaled != null) return scaled;

            // 2. Content/File URI from MediaMetadata (Spotify Android 8.9+ often sends URI instead of inline Bitmap)
            String[] uriKeys = new String[]{
                    MediaMetadata.METADATA_KEY_ALBUM_ART_URI,
                    MediaMetadata.METADATA_KEY_ART_URI,
                    MediaMetadata.METADATA_KEY_DISPLAY_ICON_URI
            };
            Context ctx = appContext;
            if (ctx != null) {
                for (String key : uriKeys) {
                    String u = meta.getString(key);
                    if (u != null && (u.startsWith("content://") || u.startsWith("file://"))) {
                        Bitmap loaded = loadScaledFromUri(ctx, Uri.parse(u));
                        if (loaded != null) return loaded;
                    }
                }
            }
        }

        // 3. Fallback: active Spotify media notification large icon
        MediaListenerService svc = activeService;
        if (svc != null) {
            try {
                StatusBarNotification[] active = svc.getActiveNotifications();
                if (active != null) {
                    String activePkg = spotifyController != null ? spotifyController.getPackageName() : null;
                    for (StatusBarNotification sbn : active) {
                        if (sbn != null && isSupportedMusicPackage(sbn.getPackageName())) {
                            if (activePkg != null && !activePkg.equals(sbn.getPackageName())) {
                                continue;
                            }
                            Bitmap fromNotif = extractArtFromNotification(sbn);
                            if (fromNotif != null) {
                                notifArtCache = fromNotif;
                                return fromNotif;
                            }
                        }
                    }
                }
            } catch (Throwable ignored) {}
        }

        if (notifArtCache != null && !notifArtCache.isRecycled()) {
            return notifArtCache;
        }
        return null;
    }

    private static Bitmap extractArtFromNotification(StatusBarNotification sbn) {
        if (sbn == null) return null;
        Notification n = sbn.getNotification();
        if (n == null) return null;
        Context ctx = appContext;
        try {
            Icon largeIcon = n.getLargeIcon();
            if (largeIcon != null && ctx != null) {
                Drawable d = largeIcon.loadDrawable(ctx);
                if (d instanceof BitmapDrawable) {
                    Bitmap scaled = scaleToTarget(((BitmapDrawable) d).getBitmap());
                    if (scaled != null) return scaled;
                } else if (d != null) {
                    Bitmap b = Bitmap.createBitmap(96, 96, Bitmap.Config.ARGB_8888);
                    Canvas cv = new Canvas(b);
                    d.setBounds(0, 0, 96, 96);
                    d.draw(cv);
                    return b;
                }
            }
        } catch (Throwable ignored) {}
        try {
            if (n.extras != null) {
                Object obj = n.extras.get(Notification.EXTRA_LARGE_ICON);
                if (obj instanceof Bitmap) {
                    return scaleToTarget((Bitmap) obj);
                }
            }
        } catch (Throwable ignored) {}
        return null;
    }

    private static Bitmap loadScaledFromUri(Context ctx, Uri uri) {
        try (InputStream is = ctx.getContentResolver().openInputStream(uri)) {
            if (is == null) return null;
            Bitmap decoded = BitmapFactory.decodeStream(is);
            Bitmap scaled = scaleToTarget(decoded);
            if (decoded != null && decoded != scaled && !decoded.isRecycled()) {
                decoded.recycle();
            }
            return scaled;
        } catch (Throwable ignored) {
            return null;
        }
    }

    private static Bitmap scaleToTarget(Bitmap raw) {
        if (raw == null || raw.isRecycled() || raw.getWidth() <= 0 || raw.getHeight() <= 0) {
            return null;
        }
        int target = 96;
        try {
            if (raw.getWidth() == target && raw.getHeight() == target) {
                return raw.copy(Bitmap.Config.ARGB_8888, false);
            }
            return Bitmap.createScaledBitmap(raw, target, target, true);
        } catch (Throwable ignored) {
            return null;
        }
    }

    private static String safeStr(String s) {
        return s != null ? s : "";
    }
}
