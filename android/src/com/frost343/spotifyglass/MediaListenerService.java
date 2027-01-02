package com.frost343.spotifyglass;

import android.app.Notification;
import android.app.PendingIntent;
import android.content.ComponentName;
import android.content.Context;
import android.content.Intent;
import android.graphics.Bitmap;
import android.media.MediaMetadata;
import android.media.session.MediaController;
import android.media.session.MediaSession;
import android.media.session.MediaSessionManager;
import android.media.session.PlaybackState;
import android.os.Handler;
import android.os.Looper;
import android.os.Parcelable;
import android.os.SystemClock;
import android.provider.Settings;
import android.service.notification.NotificationListenerService;
import android.service.notification.StatusBarNotification;
import android.view.KeyEvent;

import com.frost343.spotifyglass.media.MediaArtExtractor;
import com.frost343.spotifyglass.media.PlayerRegistry;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.HashSet;
import java.util.Iterator;
import java.util.List;
import java.util.Map;
import java.util.Set;

/**
 * Event-driven universal Android media listener using MediaSessionManager + NotificationListenerService.
 * Delegates package classification to PlayerRegistry and metadata/artwork extraction to MediaArtExtractor.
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
    private static volatile boolean onlyMusicPlayers = false;

    private static MediaSessionManager sessionManager;
    private static MediaController activeController;
    private static ComponentName componentName;
    private static boolean sessionsRegistered = false;
    private static String lastActivePackage = "";

    private static final Map<MediaSession.Token, MediaController> watchedControllers = new HashMap<>();
    private static final Map<MediaSession.Token, MediaController.Callback> watchedCallbacks = new HashMap<>();

    private static String cachedTrackKey = "";
    private static Bitmap cachedArt = null;
    private static long cachedArtHash = 0L;
    private static int cachedAccent1 = ColorExtractor.DEFAULT_ACCENT1;
    private static int cachedAccent2 = ColorExtractor.DEFAULT_ACCENT2;
    private static int cachedAmbient = ColorExtractor.DEFAULT_AMBIENT;
    private static boolean cachedAchromatic = false;
    private static int artRetryCount = 0;
    private static long trackChangedAtMs = 0L;
    private static boolean forceArtRecheck = false;

    private static final Runnable ART_RETRY_TASK = () -> {
        if (activeController != null && artRetryCount < 4) {
            artRetryCount++;
            forceArtRecheck = true;
            publishCurrentState();
        }
    };

    private static final MediaSessionManager.OnActiveSessionsChangedListener SESSIONS_LISTENER =
            MediaListenerService::attachToBestSession;

    public static void ensureAttached(Context ctx) {
        if (ctx == null) return;
        final Context appCtx = ctx.getApplicationContext();
        appContext = appCtx;
        MAIN_HANDLER.post(() -> {
            loadPrefsInternal(appCtx);
            PlayerRegistry.scanInstalledMusicAppsIfNeeded(appCtx);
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

    public static void reloadPrefs(Context ctx) {
        if (ctx == null) return;
        final Context appCtx = ctx.getApplicationContext();
        appContext = appCtx;
        MAIN_HANDLER.post(() -> {
            loadPrefsInternal(appCtx);
            refreshSessionsInternal();
        });
    }

    private static void loadPrefsInternal(Context ctx) {
        try {
            AppPrefs p = new AppPrefs(ctx);
            onlyMusicPlayers = p.onlyMusicPlayers;
            if (lastActivePackage.isEmpty() && p.lastPlayerPackage != null && !p.lastPlayerPackage.isEmpty()) {
                lastActivePackage = p.lastPlayerPackage;
            }
        } catch (Throwable ignored) {}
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
        MediaController c = activeController;
        if (c == null) {
            refreshSessionsInternal();
            c = activeController;
        }
        if (c == null) return;
        try {
            PlaybackState ps = c.getPlaybackState();
            int st = ps != null ? ps.getState() : PlaybackState.STATE_NONE;
            boolean isPlayingNow = (st == PlaybackState.STATE_PLAYING || st == PlaybackState.STATE_BUFFERING);
            long actions = ps != null ? ps.getActions() : 0L;
            if (isPlayingNow) {
                if (actions == 0L || (actions & (PlaybackState.ACTION_PAUSE | PlaybackState.ACTION_PLAY_PAUSE)) != 0L) {
                    c.getTransportControls().pause();
                } else {
                    dispatchMediaKey(c, KeyEvent.KEYCODE_MEDIA_PLAY_PAUSE);
                }
            } else {
                if (actions == 0L || (actions & (PlaybackState.ACTION_PLAY | PlaybackState.ACTION_PLAY_PAUSE)) != 0L) {
                    c.getTransportControls().play();
                } else {
                    dispatchMediaKey(c, KeyEvent.KEYCODE_MEDIA_PLAY_PAUSE);
                }
            }
        } catch (Throwable ignored) {}
    }

    public static void next() {
        MediaController c = activeController;
        if (c == null) return;
        try {
            PlaybackState ps = c.getPlaybackState();
            long actions = ps != null ? ps.getActions() : 0L;
            if (actions == 0L || (actions & PlaybackState.ACTION_SKIP_TO_NEXT) != 0L) {
                c.getTransportControls().skipToNext();
            } else {
                dispatchMediaKey(c, KeyEvent.KEYCODE_MEDIA_NEXT);
            }
        } catch (Throwable ignored) {}
    }

    public static void prev() {
        MediaController c = activeController;
        if (c == null) return;
        try {
            PlaybackState ps = c.getPlaybackState();
            long actions = ps != null ? ps.getActions() : 0L;
            if (actions == 0L || (actions & PlaybackState.ACTION_SKIP_TO_PREVIOUS) != 0L) {
                c.getTransportControls().skipToPrevious();
            } else {
                dispatchMediaKey(c, KeyEvent.KEYCODE_MEDIA_PREVIOUS);
            }
        } catch (Throwable ignored) {}
    }

    public static void seekTo(long ms) {
        MediaController c = activeController;
        if (c != null) {
            try {
                c.getTransportControls().seekTo(Math.max(0L, ms));
            } catch (Throwable ignored) {}
        }
    }

    private static void dispatchMediaKey(MediaController c, int keyCode) {
        try {
            long now = SystemClock.uptimeMillis();
            c.dispatchMediaButtonEvent(new KeyEvent(now, now, KeyEvent.ACTION_DOWN, keyCode, 0));
            c.dispatchMediaButtonEvent(new KeyEvent(now, now + 10L, KeyEvent.ACTION_UP, keyCode, 0));
        } catch (Throwable ignored) {}
    }

    public static void openSpotify(Context ctx) {
        openActivePlayer(ctx);
    }

    public static void openActivePlayer(Context ctx) {
        if (ctx == null) return;

        // 1. Prefer active controller's own session activity
        MediaController c = activeController;
        if (c != null) {
            try {
                PendingIntent pi = c.getSessionActivity();
                if (pi != null) {
                    pi.send();
                    return;
                }
            } catch (Throwable ignored) {}
            if (PlayerRegistry.tryLaunchPackage(ctx, c.getPackageName())) {
                return;
            }
        }

        // 2. Last connected player package
        String lastPkg = lastActivePackage;
        if (lastPkg == null || lastPkg.isEmpty()) {
            try {
                lastPkg = new AppPrefs(ctx).lastPlayerPackage;
            } catch (Throwable ignored) {}
        }
        if (PlayerRegistry.tryLaunchPackage(ctx, lastPkg)) {
            return;
        }

        // 3. Popular known music apps
        for (String pkg : PlayerRegistry.KNOWN_LAUNCH_PACKAGES) {
            if (PlayerRegistry.tryLaunchPackage(ctx, pkg)) {
                return;
            }
        }

        // 4. Dynamically discovered CATEGORY_APP_MUSIC players
        PlayerRegistry.scanInstalledMusicAppsIfNeeded(ctx);
        for (String pkg : PlayerRegistry.getDiscoveredMusicPackages()) {
            if (PlayerRegistry.tryLaunchPackage(ctx, pkg)) {
                return;
            }
        }

        // 5. Generic Android music app selector fallback
        try {
            Intent musicSelector = Intent.makeMainSelectorActivity(Intent.ACTION_MAIN, Intent.CATEGORY_APP_MUSIC);
            musicSelector.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
            ctx.startActivity(musicSelector);
        } catch (Throwable ignored) {}
    }

    @Override
    public void onCreate() {
        super.onCreate();
        activeService = this;
        appContext = getApplicationContext();
        ensureAttached(this);
        restoreOverlayIfWanted();
    }

    @Override
    public void onListenerConnected() {
        super.onListenerConnected();
        activeService = this;
        appContext = getApplicationContext();
        ensureAttached(this);
        restoreOverlayIfWanted();
    }

    private void restoreOverlayIfWanted() {
        try {
            AppPrefs p = new AppPrefs(this);
            if (p.widgetWanted && !OverlayService.isRunning && Settings.canDrawOverlays(this)) {
                startService(new Intent(this, OverlayService.class).setAction(OverlayService.ACTION_START));
            }
        } catch (Throwable ignored) {}
    }

    @Override
    public void onNotificationPosted(StatusBarNotification sbn) {
        if (sbn == null) return;
        String pkg = sbn.getPackageName();
        if (PlayerRegistry.isBlockedPackage(pkg)) return;

        boolean mediaNotif = MediaArtExtractor.isMediaNotification(sbn);
        boolean relevantPkg = mediaNotif
                || (sbn.isOngoing() && (PlayerRegistry.isDedicatedMusicPackage(pkg) || pkg.equals(lastActivePackage)));
        if (!relevantPkg) return;

        MediaArtExtractor.cacheArtFromNotification(appContext, sbn);
        forceArtRecheck = true;
        requestRefresh();
    }

    @Override
    public void onNotificationRemoved(StatusBarNotification sbn) {
        if (sbn == null) return;
        String pkg = sbn.getPackageName();
        if (pkg == null) return;
        if (MediaArtExtractor.isMediaNotification(sbn)
                || pkg.equals(lastActivePackage)
                || MediaArtExtractor.hasCachedArt(pkg)) {
            MediaArtExtractor.clearCachedArt(pkg);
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
            attachToBestSession(controllers);
        } catch (SecurityException ignored) {
            detachAllWatchedControllers();
            activeController = null;
            publishCurrentState();
        }
    }

    private static void attachToBestSession(List<MediaController> systemControllers) {
        List<MediaController> candidates = new ArrayList<>();
        Set<MediaSession.Token> seenTokens = new HashSet<>();

        if (systemControllers != null) {
            for (MediaController mc : systemControllers) {
                if (mc == null) continue;
                MediaSession.Token tok = mc.getSessionToken();
                if (tok != null && !seenTokens.add(tok)) continue;
                candidates.add(mc);
            }
        }

        // Supplement with MediaSession tokens embedded in active MediaStyle notifications
        MediaListenerService svc = activeService;
        Context ctx = appContext;
        if (svc != null && ctx != null) {
            try {
                StatusBarNotification[] activeNotifs = svc.getActiveNotifications();
                if (activeNotifs != null) {
                    for (StatusBarNotification sbn : activeNotifs) {
                        if (sbn == null || PlayerRegistry.isBlockedPackage(sbn.getPackageName())) continue;
                        Notification n = sbn.getNotification();
                        if (n == null || n.extras == null) continue;
                        Parcelable p = n.extras.getParcelable(Notification.EXTRA_MEDIA_SESSION);
                        if (p instanceof MediaSession.Token) {
                            MediaSession.Token tok = (MediaSession.Token) p;
                            if (seenTokens.add(tok)) {
                                try {
                                    candidates.add(new MediaController(ctx, tok));
                                } catch (Throwable ignored) {}
                            }
                        }
                    }
                }
            } catch (Throwable ignored) {}
        }

        syncWatchedControllers(candidates);

        MediaController best = null;
        int bestScore = -1;
        MediaSession.Token currentToken = activeController != null ? activeController.getSessionToken() : null;

        for (MediaController mc : candidates) {
            int score = scoreController(mc, currentToken);
            if (score > bestScore) {
                bestScore = score;
                best = mc;
            }
        }

        activeController = best;

        if (activeController != null) {
            String pkg = activeController.getPackageName();
            if (pkg != null && !pkg.isEmpty()) {
                lastActivePackage = pkg;
                if (ctx != null) {
                    try {
                        new AppPrefs(ctx).saveLastPlayerPackage(pkg);
                    } catch (Throwable ignored) {}
                }
            }
        }

        publishCurrentState();
    }

    private static void syncWatchedControllers(List<MediaController> candidates) {
        Set<MediaSession.Token> aliveTokens = new HashSet<>();
        for (MediaController mc : candidates) {
            if (mc == null || PlayerRegistry.isBlockedPackage(mc.getPackageName())) continue;
            MediaSession.Token tok = mc.getSessionToken();
            if (tok == null) continue;
            aliveTokens.add(tok);
            if (!watchedControllers.containsKey(tok)) {
                final MediaSession.Token tokenRef = tok;
                MediaController.Callback cb = new MediaController.Callback() {
                    @Override
                    public void onMetadataChanged(MediaMetadata metadata) {
                        if (isActiveToken(tokenRef)) {
                            forceArtRecheck = true;
                            publishCurrentState();
                        } else if (activeController == null) {
                            refreshSessionsInternal();
                        }
                    }

                    @Override
                    public void onPlaybackStateChanged(PlaybackState state) {
                        if (isActiveToken(tokenRef)) {
                            int st = state != null ? state.getState() : PlaybackState.STATE_NONE;
                            if (st == PlaybackState.STATE_PLAYING) {
                                publishCurrentState();
                            } else {
                                refreshSessionsInternal();
                            }
                        } else if (state != null
                                && (state.getState() == PlaybackState.STATE_PLAYING
                                || state.getState() == PlaybackState.STATE_BUFFERING)) {
                            refreshSessionsInternal();
                        }
                    }

                    @Override
                    public void onSessionDestroyed() {
                        removeWatchedToken(tokenRef);
                        if (isActiveToken(tokenRef)) {
                            activeController = null;
                        }
                        refreshSessionsInternal();
                    }
                };
                try {
                    mc.registerCallback(cb, MAIN_HANDLER);
                    watchedControllers.put(tok, mc);
                    watchedCallbacks.put(tok, cb);
                } catch (Throwable ignored) {}
            }
        }

        Iterator<Map.Entry<MediaSession.Token, MediaController>> it = watchedControllers.entrySet().iterator();
        while (it.hasNext()) {
            Map.Entry<MediaSession.Token, MediaController> entry = it.next();
            MediaSession.Token tok = entry.getKey();
            if (!aliveTokens.contains(tok)) {
                MediaController.Callback cb = watchedCallbacks.remove(tok);
                if (cb != null) {
                    try {
                        entry.getValue().unregisterCallback(cb);
                    } catch (Throwable ignored) {}
                }
                it.remove();
            }
        }
    }

    private static void removeWatchedToken(MediaSession.Token tok) {
        MediaController mc = watchedControllers.remove(tok);
        MediaController.Callback cb = watchedCallbacks.remove(tok);
        if (mc != null && cb != null) {
            try {
                mc.unregisterCallback(cb);
            } catch (Throwable ignored) {}
        }
    }

    private static void detachAllWatchedControllers() {
        for (Map.Entry<MediaSession.Token, MediaController> entry : watchedControllers.entrySet()) {
            MediaController.Callback cb = watchedCallbacks.get(entry.getKey());
            if (cb != null) {
                try {
                    entry.getValue().unregisterCallback(cb);
                } catch (Throwable ignored) {}
            }
        }
        watchedControllers.clear();
        watchedCallbacks.clear();
    }

    private static boolean isActiveToken(MediaSession.Token tok) {
        return activeController != null
                && tok != null
                && tok.equals(activeController.getSessionToken());
    }

    private static int scoreController(MediaController mc, MediaSession.Token currentToken) {
        if (mc == null) return -1;
        String pkg = mc.getPackageName();
        if (PlayerRegistry.isBlockedPackage(pkg)) return -1;

        boolean dedicated = PlayerRegistry.isDedicatedMusicPackage(pkg);
        boolean browserOrVideo = !dedicated && PlayerRegistry.isBrowserOrVideoPackage(pkg);
        if (onlyMusicPlayers && browserOrVideo) {
            return -1;
        }

        MediaMetadata meta = null;
        PlaybackState ps = null;
        try {
            meta = mc.getMetadata();
            ps = mc.getPlaybackState();
        } catch (Throwable ignored) {}

        int st = ps != null ? ps.getState() : PlaybackState.STATE_NONE;
        boolean playing = (st == PlaybackState.STATE_PLAYING);
        boolean buffering = (st == PlaybackState.STATE_BUFFERING
                || st == PlaybackState.STATE_CONNECTING
                || st == PlaybackState.STATE_FAST_FORWARDING
                || st == PlaybackState.STATE_REWINDING);
        boolean paused = (st == PlaybackState.STATE_PAUSED);
        boolean stopped = (st == PlaybackState.STATE_STOPPED);

        String title = MediaArtExtractor.extractTitleFromMetadata(meta);
        if (title.isEmpty()) {
            title = MediaArtExtractor.findNotificationText(activeService, pkg, true);
        }
        boolean hasTitle = !title.isEmpty();

        long actions = ps != null ? ps.getActions() : 0L;
        boolean hasTransport = (actions & (PlaybackState.ACTION_PLAY
                | PlaybackState.ACTION_PAUSE
                | PlaybackState.ACTION_PLAY_PAUSE
                | PlaybackState.ACTION_SKIP_TO_NEXT
                | PlaybackState.ACTION_SKIP_TO_PREVIOUS)) != 0L;

        if (!playing && !buffering && !paused && !(stopped && hasTitle)) {
            return -1;
        }
        if (!dedicated && !hasTitle && !hasTransport) {
            return -1;
        }

        int score;
        if (playing) {
            score = dedicated ? 100 : (browserOrVideo ? 80 : 92);
        } else if (buffering) {
            score = dedicated ? 78 : (browserOrVideo ? 60 : 70);
        } else if (paused) {
            if (hasTitle) {
                score = dedicated ? 50 : (browserOrVideo ? 30 : 42);
            } else {
                score = dedicated ? 24 : (browserOrVideo ? 12 : 18);
            }
        } else {
            score = dedicated ? 22 : (browserOrVideo ? 10 : 16);
        }

        if (!playing && pkg.equals(lastActivePackage)) {
            score += 15;
        }
        MediaSession.Token tok = mc.getSessionToken();
        if (currentToken != null && currentToken.equals(tok)) {
            score += 2;
        }
        return score;
    }

    private static void publishCurrentState() {
        MediaState next;
        if (activeController == null) {
            cachedTrackKey = "";
            cachedArt = null;
            cachedArtHash = 0L;
            cachedAccent1 = ColorExtractor.DEFAULT_ACCENT1;
            cachedAccent2 = ColorExtractor.DEFAULT_ACCENT2;
            cachedAmbient = ColorExtractor.DEFAULT_AMBIENT;
            cachedAchromatic = false;
            forceArtRecheck = false;
            MAIN_HANDLER.removeCallbacks(ART_RETRY_TASK);
            next = MediaState.idle();
        } else {
            String activePkg = activeController.getPackageName() != null ? activeController.getPackageName() : "";
            String playerLabel = PlayerRegistry.resolvePlayerLabel(appContext, activePkg);

            MediaMetadata meta = null;
            PlaybackState ps = null;
            try {
                meta = activeController.getMetadata();
                ps = activeController.getPlaybackState();
            } catch (Exception ignored) {}

            String title = MediaArtExtractor.extractTitleFromMetadata(meta);
            String artist = MediaArtExtractor.extractArtistFromMetadata(meta);

            if (title.isEmpty()) {
                title = MediaArtExtractor.findNotificationText(activeService, activePkg, true);
            }
            if (artist.isEmpty()) {
                artist = MediaArtExtractor.cleanArtist(
                        MediaArtExtractor.findNotificationText(activeService, activePkg, false));
            }

            long durationMs = meta != null ? Math.max(0L, meta.getLong(MediaMetadata.METADATA_KEY_DURATION)) : 0L;

            int st = ps != null ? ps.getState() : PlaybackState.STATE_NONE;
            boolean playing = (st == PlaybackState.STATE_PLAYING);
            boolean buffering = (st == PlaybackState.STATE_BUFFERING
                    || st == PlaybackState.STATE_CONNECTING
                    || st == PlaybackState.STATE_FAST_FORWARDING
                    || st == PlaybackState.STATE_REWINDING);
            boolean paused = (st == PlaybackState.STATE_PAUSED);

            long posMs = 0L;
            long syncTime = SystemClock.elapsedRealtime();
            float speed = 1.0f;
            if (ps != null) {
                posMs = Math.max(0L, ps.getPosition());
                long lastUpdate = ps.getLastPositionUpdateTime();
                if (lastUpdate > 0L) {
                    syncTime = lastUpdate;
                }
                if (ps.getPlaybackSpeed() > 0.05f) {
                    speed = ps.getPlaybackSpeed();
                }
            }

            String trackKey = activePkg + "|" + title + "|" + artist + "|" + durationMs;
            boolean trackChanged = !trackKey.equals(cachedTrackKey);
            long nowMs = SystemClock.elapsedRealtime();
            if (trackChanged) {
                artRetryCount = 0;
                trackChangedAtMs = nowMs;
                MAIN_HANDLER.removeCallbacks(ART_RETRY_TASK);
            }
            boolean inVerifyWindow = (nowMs - trackChangedAtMs) < 3200L;
            boolean shouldCheckArt = trackChanged || cachedArt == null || forceArtRecheck || inVerifyWindow;
            forceArtRecheck = false;
            if (shouldCheckArt) {
                Bitmap art = MediaArtExtractor.extractScaledArt(appContext, activeService, meta, activePkg, title);
                long newHash = computeArtFingerprint(art);
                boolean artUpdated = (art != null && newHash != cachedArtHash)
                        || (art == null && trackChanged);
                if (artUpdated) {
                    cachedArt = art;
                    cachedArtHash = (art != null) ? newHash : 0L;
                    if (cachedArt != null) {
                        ColorExtractor.CoverPalette pal = ColorExtractor.extractCoverPalette(cachedArt);
                        cachedAccent1 = pal.primary;
                        cachedAccent2 = pal.secondary;
                        cachedAmbient = pal.ambient;
                        cachedAchromatic = pal.isAchromatic;
                    } else {
                        cachedAccent1 = ColorExtractor.DEFAULT_ACCENT1;
                        cachedAccent2 = ColorExtractor.DEFAULT_ACCENT2;
                        cachedAmbient = ColorExtractor.DEFAULT_AMBIENT;
                        cachedAchromatic = false;
                    }
                }
                cachedTrackKey = trackKey;
            }

            boolean connected = !title.isEmpty() || playing || paused || buffering;
            if (connected) {
                if (cachedArt == null && artRetryCount < 4) {
                    MAIN_HANDLER.removeCallbacks(ART_RETRY_TASK);
                    MAIN_HANDLER.postDelayed(ART_RETRY_TASK, artRetryCount == 0 ? 350L : 850L);
                } else if (trackChanged && cachedArt != null) {
                    // Delayed cover verify: players like Spotify often push old art first, then the real cover 0.5-1.5s later
                    MAIN_HANDLER.removeCallbacks(ART_RETRY_TASK);
                    MAIN_HANDLER.postDelayed(ART_RETRY_TASK, 750L);
                } else if (inVerifyWindow && artRetryCount == 1) {
                    MAIN_HANDLER.removeCallbacks(ART_RETRY_TASK);
                    MAIN_HANDLER.postDelayed(ART_RETRY_TASK, 1400L);
                }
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
                    cachedAccent2,
                    cachedAmbient,
                    cachedAchromatic,
                    activePkg,
                    playerLabel,
                    speed
            );
        }

        lastState = next;
        StateListener l = listener;
        if (l != null) {
            MAIN_HANDLER.post(() -> l.onMediaStateChanged(next));
        }
    }

    private static long computeArtFingerprint(Bitmap bmp) {
        if (bmp == null || bmp.isRecycled()) return 0L;
        int w = bmp.getWidth();
        int h = bmp.getHeight();
        if (w <= 0 || h <= 0) return 0L;
        long hash = 1469598103934665603L;
        for (int gy = 0; gy < 4; gy++) {
            int py = Math.min(h - 1, (gy * h) / 4 + h / 8);
            for (int gx = 0; gx < 4; gx++) {
                int px = Math.min(w - 1, (gx * w) / 4 + w / 8);
                int c = bmp.getPixel(px, py);
                hash ^= (c & 0xFFFFFFFFL);
                hash *= 1099511628211L;
            }
        }
        return hash == 0L ? 1L : hash;
    }
}
