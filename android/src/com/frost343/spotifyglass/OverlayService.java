package com.frost343.spotifyglass;

import android.app.Service;
import android.content.Context;
import android.content.Intent;
import android.content.res.Configuration;
import android.graphics.PixelFormat;
import android.graphics.Rect;
import android.os.Build;
import android.os.IBinder;
import android.provider.Settings;
import android.util.DisplayMetrics;
import android.view.Gravity;
import android.view.MotionEvent;
import android.view.View;
import android.view.WindowManager;

/**
 * Silent overlay service (zero persistent notification) managing the TYPE_APPLICATION_OVERLAY
 * Liquid Glass gaming widget. Process stays alive via system-bound MediaListenerService.
 */
public class OverlayService extends Service implements LiquidGlassOverlayView.HostCallbacks {
    public static final String ACTION_START = "com.frost343.spotifyglass.START";
    public static final String ACTION_STOP = "com.frost343.spotifyglass.STOP";
    public static final String ACTION_TOGGLE_GHOST = "com.frost343.spotifyglass.TOGGLE_GHOST";
    public static final String ACTION_TOGGLE_VIS = "com.frost343.spotifyglass.TOGGLE_VIS";
    public static final String ACTION_REFRESH_PREFS = "com.frost343.spotifyglass.REFRESH_PREFS";
    public static final String ACTION_CENTER = "com.frost343.spotifyglass.CENTER";

    public static volatile boolean isRunning = false;
    public static volatile boolean isGhostMode = false;

    private WindowManager windowManager;
    private WindowManager.LayoutParams lp;
    private LiquidGlassOverlayView overlayView;
    private View ghostControlsView;
    private WindowManager.LayoutParams ghostLp;
    private boolean ghostControlsAttached = false;
    private final Rect tmpGhostBounds = new Rect();
    private AppPrefs prefs;

    private boolean userHidden = false;
    private MediaState latestMedia = MediaState.idle();

    @Override
    public IBinder onBind(Intent intent) {
        return null;
    }

    @Override
    public void onCreate() {
        super.onCreate();
        isRunning = true;
        isGhostMode = false;
        prefs = new AppPrefs(this);
        windowManager = (WindowManager) getSystemService(Context.WINDOW_SERVICE);

        if (!Settings.canDrawOverlays(this)) {
            stopSelf();
            return;
        }

        overlayView = new LiquidGlassOverlayView(this, prefs, this);
        int flags = WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE
                | WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN
                | WindowManager.LayoutParams.FLAG_LAYOUT_NO_LIMITS
                | WindowManager.LayoutParams.FLAG_WATCH_OUTSIDE_TOUCH;

        lp = new WindowManager.LayoutParams(
                overlayView.desiredWidthPx(),
                overlayView.desiredHeightPx(),
                WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY,
                flags,
                PixelFormat.TRANSLUCENT
        );
        lp.gravity = Gravity.TOP | Gravity.START;
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
            lp.layoutInDisplayCutoutMode = WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES;
        }

        applyInitialPosition();
        windowManager.addView(overlayView, lp);

        MediaListenerService.setStateListener(state -> {
            latestMedia = state;
            if (overlayView != null) {
                overlayView.setMediaState(state);
            }
            applyVisibility();
        });
        MediaListenerService.ensureAttached(this);
    }

    @Override
    public int onStartCommand(Intent intent, int flags, int startId) {
        String action = intent != null ? intent.getAction() : ACTION_START;
        if (ACTION_STOP.equals(action)) {
            if (prefs != null) {
                prefs.widgetWanted = false;
                prefs.save();
            }
            stopSelf();
            return START_NOT_STICKY;
        } else if (ACTION_TOGGLE_GHOST.equals(action)) {
            onToggleGhostMode();
        } else if (ACTION_TOGGLE_VIS.equals(action)) {
            userHidden = !userHidden;
            applyVisibility();
        } else if (ACTION_CENTER.equals(action)) {
            centerTop();
        } else if (ACTION_REFRESH_PREFS.equals(action)) {
            prefs = new AppPrefs(this);
            MediaListenerService.reloadPrefs(this);
            if (overlayView != null) {
                overlayView.onExternalSizeChanged();
                if (!prefs.edgeSnapEnabled && overlayView.getMode() == LiquidGlassOverlayView.Mode.EDGE_TAB) {
                    overlayView.forceEdgeMode(false);
                }
            }
            applyVisibility();
        } else if (ACTION_START.equals(action)) {
            userHidden = false;
            if (prefs != null && !prefs.widgetWanted) {
                prefs.widgetWanted = true;
                prefs.save();
            }
            MediaListenerService.ensureAttached(this);
            applyVisibility();
        }
        return START_STICKY;
    }

    @Override
    public void onTaskRemoved(Intent rootIntent) {
        // Keep the floating widget alive when the user closes or swipes away MainActivity
        if (prefs != null) {
            prefs.reload();
        }
        if (prefs != null && prefs.widgetWanted) {
            MediaListenerService.ensureAttached(this);
            applyVisibility();
        }
        super.onTaskRemoved(rootIntent);
    }

    @Override
    public void onConfigurationChanged(Configuration newConfig) {
        super.onConfigurationChanged(newConfig);
        if (overlayView != null && lp != null) {
            overlayView.collapseIfExpanded();
            applyInitialPosition();
            safeUpdateLayout();
        }
    }

    @Override
    public void onDestroy() {
        isRunning = false;
        isGhostMode = false;
        MediaListenerService.setStateListener(null);
        removeGhostControlsProxy();
        if (overlayView != null) {
            overlayView.destroy();
            try {
                windowManager.removeView(overlayView);
            } catch (Exception ignored) {}
            overlayView = null;
        }
        super.onDestroy();
    }

    @Override
    public void onRequestWindowResize(int wPx, int hPx, boolean centerFromCurrent) {
        if (lp == null || overlayView == null) return;
        DisplayMetrics dm = screenMetrics();
        int prevW = lp.width;
        if (centerFromCurrent && overlayView.getMode() != LiquidGlassOverlayView.Mode.EDGE_TAB) {
            int cx = lp.x + prevW / 2;
            lp.x = cx - wPx / 2;
        } else if (overlayView.getMode() == LiquidGlassOverlayView.Mode.EDGE_TAB) {
            lp.x = (prefs.edgeSide == AppPrefs.EDGE_LEFT) ? 0 : (dm.widthPixels - wPx);
        }
        lp.width = wPx;
        lp.height = hPx;
        clampParams(dm);
        safeUpdateLayout();
        syncGhostControlsProxy();
    }

    @Override
    public void onResizeCardWindow(int wPx, int hPx) {
        if (lp == null || overlayView == null) return;
        DisplayMetrics dm = screenMetrics();
        lp.width = wPx;
        lp.height = hPx;
        clampParams(dm);
        safeUpdateLayout();
        syncGhostControlsProxy();
    }

    @Override
    public void onDragWindowBy(int dx, int dy) {
        if (lp == null || overlayView == null) return;
        DisplayMetrics dm = screenMetrics();
        lp.x += dx;
        lp.y += dy;
        clampParams(dm);
        safeUpdateLayout();
    }

    @Override
    public void onDragFinished(int centerX) {
        if (lp == null || overlayView == null) return;
        DisplayMetrics dm = screenMetrics();
        float dp = dm.density;
        int snapThreshold = Math.round(18f * dp);

        if (prefs.edgeSnapEnabled && overlayView.getMode() != LiquidGlassOverlayView.Mode.CARD) {
            if (lp.x <= snapThreshold) {
                prefs.edgeSide = AppPrefs.EDGE_LEFT;
                overlayView.forceEdgeMode(true);
                lp.x = 0;
            } else if (lp.x + lp.width >= dm.widthPixels - snapThreshold) {
                prefs.edgeSide = AppPrefs.EDGE_RIGHT;
                overlayView.forceEdgeMode(true);
                lp.x = dm.widthPixels - overlayView.desiredWidthPx();
            } else if (overlayView.getMode() == LiquidGlassOverlayView.Mode.EDGE_TAB) {
                overlayView.forceEdgeMode(false);
            }
        }
        clampParams(dm);
        prefs.savePosition(isLandscape(), lp.x, lp.y);
        safeUpdateLayout();
    }

    @Override
    public void onToggleGhostMode() {
        isGhostMode = !isGhostMode;
        if (lp != null) {
            if (isGhostMode) {
                lp.flags |= WindowManager.LayoutParams.FLAG_NOT_TOUCHABLE;
                lp.alpha = OemCompat.getSafeGhostAlpha(this);
            } else {
                lp.flags &= ~WindowManager.LayoutParams.FLAG_NOT_TOUCHABLE;
                lp.alpha = 1.0f;
            }
            safeUpdateLayout();
        }
        if (overlayView != null) {
            overlayView.setGhostMode(isGhostMode);
            overlayView.showToast(isGhostMode ? "Fantasma ON" : "Fantasma OFF");
        }
        syncGhostControlsProxy();
    }

    /**
     * In Ghost Mode on Pill with inline buttons enabled, attaches a tiny transparent touch-only
     * proxy window strictly over [Play/Pause, Next] so ONLY those two buttons are clickable while
     * the rest of the Pill remains 100% click-through (FLAG_NOT_TOUCHABLE).
     */
    private void syncGhostControlsProxy() {
        if (windowManager == null || overlayView == null || lp == null || prefs == null) {
            removeGhostControlsProxy();
            return;
        }
        boolean wantProxy = isGhostMode
                && overlayView.getVisibility() == View.VISIBLE
                && overlayView.getPillControlsBoundsPx(tmpGhostBounds);
        if (!wantProxy) {
            removeGhostControlsProxy();
            return;
        }

        if (ghostControlsView == null) {
            ghostControlsView = new View(this);
            ghostControlsView.setOnTouchListener((v, ev) -> {
                if (ev.getActionMasked() == MotionEvent.ACTION_UP) {
                    boolean isPlayHalf = ev.getX() < (v.getWidth() * 0.5f);
                    if (isPlayHalf) {
                        boolean nextPlay = !latestMedia.playing;
                        MediaListenerService.playPause();
                        if (overlayView != null) {
                            overlayView.showToast(nextPlay ? "Play" : "Pausa");
                        }
                    } else {
                        MediaListenerService.next();
                        if (overlayView != null) {
                            overlayView.showToast("Siguiente");
                        }
                    }
                }
                return true;
            });
            ghostLp = new WindowManager.LayoutParams(
                    tmpGhostBounds.width(),
                    tmpGhostBounds.height(),
                    WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY,
                    WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE
                            | WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN
                            | WindowManager.LayoutParams.FLAG_LAYOUT_NO_LIMITS,
                    PixelFormat.TRANSLUCENT
            );
            ghostLp.gravity = Gravity.TOP | Gravity.START;
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
                ghostLp.layoutInDisplayCutoutMode = WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES;
            }
        }

        ghostLp.x = lp.x + tmpGhostBounds.left;
        ghostLp.y = lp.y + tmpGhostBounds.top;
        ghostLp.width = Math.max(1, tmpGhostBounds.width());
        ghostLp.height = Math.max(1, tmpGhostBounds.height());

        try {
            if (!ghostControlsAttached) {
                windowManager.addView(ghostControlsView, ghostLp);
                ghostControlsAttached = true;
            } else {
                windowManager.updateViewLayout(ghostControlsView, ghostLp);
            }
        } catch (Exception ignored) {}
    }

    private void removeGhostControlsProxy() {
        if (ghostControlsAttached && ghostControlsView != null && windowManager != null) {
            try {
                windowManager.removeView(ghostControlsView);
            } catch (Exception ignored) {}
            ghostControlsAttached = false;
        }
    }

    @Override
    public void onOpenAppSettings() {
        try {
            Intent intent = new Intent(this, MainActivity.class);
            intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK
                    | Intent.FLAG_ACTIVITY_SINGLE_TOP
                    | Intent.FLAG_ACTIVITY_REORDER_TO_FRONT);
            startActivity(intent);
        } catch (Throwable ignored) {}
    }

    @Override
    public void onHideOverlay() {
        userHidden = true;
        applyVisibility();
    }

    @Override
    public void onPrefsChanged() {
        applyVisibility();
    }

    private void applyVisibility() {
        if (overlayView == null) return;
        boolean shouldShow = !userHidden && (!prefs.autoHideIdle || latestMedia.connected);
        int target = shouldShow ? View.VISIBLE : View.GONE;
        if (overlayView.getVisibility() != target) {
            overlayView.setVisibility(target);
        }
        syncGhostControlsProxy();
    }

    private void applyInitialPosition() {
        DisplayMetrics dm = screenMetrics();
        boolean land = isLandscape();
        float dp = dm.density;
        lp.width = overlayView.desiredWidthPx();
        lp.height = overlayView.desiredHeightPx();

        if (overlayView.getMode() == LiquidGlassOverlayView.Mode.EDGE_TAB) {
            lp.x = (prefs.edgeSide == AppPrefs.EDGE_LEFT) ? 0 : (dm.widthPixels - lp.width);
            lp.y = land ? landHasY(dm) : Math.round(dm.heightPixels * 0.34f);
        } else if (land && prefs.hasLandPos) {
            lp.x = prefs.landX;
            lp.y = prefs.landY;
        } else if (!land && prefs.hasPortPos) {
            lp.x = prefs.portX;
            lp.y = prefs.portY;
        } else {
            lp.x = (dm.widthPixels - lp.width) / 2;
            lp.y = minSafeY(dp);
        }
        clampParams(dm);
    }

    private void centerTop() {
        if (overlayView == null || lp == null) return;
        userHidden = false;
        if (overlayView.getMode() == LiquidGlassOverlayView.Mode.EDGE_TAB) {
            overlayView.forceEdgeMode(false);
        } else {
            overlayView.collapseIfExpanded();
        }
        DisplayMetrics dm = screenMetrics();
        lp.width = overlayView.desiredWidthPx();
        lp.height = overlayView.desiredHeightPx();
        lp.x = (dm.widthPixels - lp.width) / 2;
        lp.y = minSafeY(dm.density);
        clampParams(dm);
        prefs.savePosition(isLandscape(), lp.x, lp.y);
        applyVisibility();
        safeUpdateLayout();
        overlayView.showToast("Centrado");
    }

    private int minSafeY(float dp) {
        return isLandscape() ? Math.round(6f * dp) : (safeTopInsetPx(dp) + Math.round(6f * dp));
    }

    private int safeTopInsetPx(float dp) {
        int top = Math.round(32f * dp);
        int resId = getResources().getIdentifier("status_bar_height", "dimen", "android");
        if (resId > 0) {
            int resPx = getResources().getDimensionPixelSize(resId);
            if (resPx > top) top = resPx;
        }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R && windowManager != null) {
            try {
                android.view.WindowInsets insets = windowManager.getCurrentWindowMetrics().getWindowInsets();
                android.view.DisplayCutout cutout = insets.getDisplayCutout();
                if (cutout != null && cutout.getSafeInsetTop() > top) {
                    top = cutout.getSafeInsetTop();
                }
                int statusTop = insets.getInsetsIgnoringVisibility(android.view.WindowInsets.Type.statusBars()).top;
                if (statusTop > top) {
                    top = statusTop;
                }
            } catch (Throwable ignored) {}
        }
        return top;
    }

    private int landHasY(DisplayMetrics dm) {
        return prefs.hasLandPos ? prefs.landY : Math.round(dm.heightPixels * 0.42f);
    }

    private void clampParams(DisplayMetrics dm) {
        int minY = minSafeY(dm.density);
        int maxX = Math.max(0, dm.widthPixels - Math.max(1, lp.width));
        int maxY = Math.max(minY, dm.heightPixels - Math.max(1, lp.height));
        lp.x = Math.max(0, Math.min(maxX, lp.x));
        lp.y = Math.max(minY, Math.min(maxY, lp.y));
    }

    private boolean isLandscape() {
        return getResources().getConfiguration().orientation == Configuration.ORIENTATION_LANDSCAPE;
    }

    private DisplayMetrics screenMetrics() {
        DisplayMetrics dm = new DisplayMetrics();
        if (windowManager != null) {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                android.graphics.Rect b = windowManager.getCurrentWindowMetrics().getBounds();
                dm.widthPixels = b.width();
                dm.heightPixels = b.height();
                dm.density = getResources().getDisplayMetrics().density;
                return dm;
            }
            windowManager.getDefaultDisplay().getRealMetrics(dm);
        } else {
            dm = getResources().getDisplayMetrics();
        }
        return dm;
    }

    private void safeUpdateLayout() {
        if (overlayView != null && lp != null) {
            try {
                windowManager.updateViewLayout(overlayView, lp);
            } catch (Exception ignored) {}
        }
        syncGhostControlsProxy();
    }
}
