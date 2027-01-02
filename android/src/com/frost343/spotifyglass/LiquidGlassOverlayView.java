package com.frost343.spotifyglass;

import android.animation.ValueAnimator;
import android.content.Context;
import android.graphics.Canvas;
import android.media.AudioManager;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.view.MotionEvent;
import android.view.View;
import android.view.ViewConfiguration;
import android.view.animation.DecelerateInterpolator;

import com.frost343.spotifyglass.overlay.OverlayBackgroundRenderer;
import com.frost343.spotifyglass.overlay.OverlayChromeRenderer;
import com.frost343.spotifyglass.overlay.OverlayDrawUtils;
import com.frost343.spotifyglass.overlay.OverlayRenderContext;

/**
 * Custom GPU-accelerated iOS 26 Liquid Glass overlay engineered for fullscreen mobile gaming.
 * Thin View shell handling lifecycle, animation ticker, gestures, and hit-testing;
 * all drawing is delegated to the modular com.frost343.spotifyglass.overlay renderers.
 *
 * Supports:
 * - EDGE_TAB (10x44dp Game Turbo handle flush to left/right edge)
 * - PILL (Nano 108x24dp / Mini 126x28dp / Normal 154x32dp / Grande 192x32dp, inline controls & mini progress bar)
 * - CARD (resizable 216..320 x 108..166dp controller with seek, STREAM_MUSIC volume & shortcut to app settings/themes)
 */
public class LiquidGlassOverlayView extends View {
    public enum Mode {
        EDGE_TAB,
        PILL,
        CARD
    }

    public interface HostCallbacks {
        void onRequestWindowResize(int wPx, int hPx, boolean centerFromCurrent);
        void onResizeCardWindow(int wPx, int hPx);
        void onDragWindowBy(int dx, int dy);
        void onDragFinished(int centerX);
        void onToggleGhostMode();
        void onOpenAppSettings();
        void onHideOverlay();
        void onPrefsChanged();
    }

    private static final float EDGE_W_DP = 10f;
    private static final float EDGE_H_DP = 44f;

    private static final int HIT_NONE = 0;
    private static final int HIT_ART = 1;
    private static final int HIT_GHOST = 3;
    private static final int HIT_SETTINGS = 4;
    private static final int HIT_PROGRESS = 5;
    private static final int HIT_OPEN_SPOTIFY = 6;
    private static final int HIT_PREV = 7;
    private static final int HIT_PLAY = 8;
    private static final int HIT_NEXT = 9;
    private static final int HIT_MUTE = 10;
    private static final int HIT_VOLUME = 11;
    private static final int HIT_RESIZE_CORNER = 13;

    private final AppPrefs prefs;
    private final HostCallbacks host;
    private final AudioManager audioManager;
    private final int touchSlop;
    private final Handler handler = new Handler(Looper.getMainLooper());

    private final OverlayRenderContext rctx;
    private final OverlayBackgroundRenderer bgRenderer;
    private final OverlayChromeRenderer chromeRenderer;

    private boolean returnToEdge = false;
    private int targetAccent1 = ColorExtractor.DEFAULT_ACCENT1;
    private int targetAccent2 = ColorExtractor.DEFAULT_ACCENT2;
    private int targetAmbient = ColorExtractor.DEFAULT_AMBIENT;

    // Touch state
    private float downRawX, downRawY;
    private float lastRawX, lastRawY;
    private boolean isDragging = false;
    private boolean isResizing = false;
    private float resizeStartW, resizeStartH;
    private long lastResizeTapMs = 0L;
    private int activeSlider = HIT_NONE;
    private int preMuteVol = -1;
    private long lastPillTapMs = 0L;
    private Runnable pendingSingleTap = null;
    private boolean tickerRunning = false;

    private final Runnable autoCollapseTask = () -> {
        if (getMode() == Mode.CARD) {
            collapseToCompact();
        }
    };

    private final Runnable ticker = new Runnable() {
        @Override
        public void run() {
            boolean keepGoing = false;
            if (isShown()) {
                if (rctx.media.connected && rctx.media.playing) keepGoing = true;
                if (rctx.marqueeNeeded && rctx.mode != Mode.EDGE_TAB) keepGoing = true;
                if (rctx.toastText != null) {
                    if (SystemClock.elapsedRealtime() - rctx.toastStartMs >= 1200L) {
                        rctx.toastText = null;
                    } else {
                        keepGoing = true;
                    }
                }
                if (rctx.curAccent1 != targetAccent1 || rctx.curAccent2 != targetAccent2 || rctx.curAmbient != targetAmbient) {
                    rctx.curAccent1 = OverlayDrawUtils.stepColor(rctx.curAccent1, targetAccent1, 0.24f);
                    rctx.curAccent2 = OverlayDrawUtils.stepColor(rctx.curAccent2, targetAccent2, 0.24f);
                    rctx.curAmbient = OverlayDrawUtils.stepColor(rctx.curAmbient, targetAmbient, 0.24f);
                    keepGoing = true;
                }
                invalidate();
            }
            if (keepGoing) {
                long delay;
                AppTheme curTh = AppTheme.of(prefs.themeId);
                boolean animCard = (rctx.mode == Mode.CARD && rctx.media.playing
                        && (curTh.progress == AppTheme.ProgressStyle.HYPER_WAVE
                        || curTh.progress == AppTheme.ProgressStyle.WARP_TRAIL
                        || curTh.progress == AppTheme.ProgressStyle.VOCALOID_PITCH
                        || curTh.progress == AppTheme.ProgressStyle.UTAU_WAVE
                        || curTh.progress == AppTheme.ProgressStyle.JUDGMENT_CUT
                        || curTh.progress == AppTheme.ProgressStyle.STYLE_GAUGE
                        || curTh.bg == AppTheme.BgStyle.SILVER_FILIGREE
                        || curTh.bg == AppTheme.BgStyle.ZZZ_STREET
                        || curTh.bg == AppTheme.BgStyle.VOCALOID_STAGE));
                boolean transitioning = (rctx.toastText != null
                        || rctx.curAccent1 != targetAccent1
                        || rctx.curAccent2 != targetAccent2
                        || rctx.curAmbient != targetAmbient);
                if (prefs.fpsMode == AppPrefs.FPS_ECO) {
                    if (rctx.marqueeScrollingNow && rctx.mode != Mode.EDGE_TAB) {
                        delay = 83L;
                    } else if (transitioning) {
                        delay = 65L;
                    } else if ((rctx.mode == Mode.PILL && rctx.media.playing) || animCard) {
                        delay = 143L;
                    } else {
                        delay = 333L;
                    }
                } else if (prefs.fpsMode == AppPrefs.FPS_HIGH) {
                    if (rctx.marqueeScrollingNow && rctx.mode != Mode.EDGE_TAB) {
                        delay = 16L;
                    } else if (transitioning || animCard) {
                        delay = 22L;
                    } else if (rctx.mode == Mode.PILL && rctx.media.playing) {
                        delay = 33L;
                    } else {
                        delay = 200L;
                    }
                } else {
                    if (rctx.marqueeScrollingNow && rctx.mode != Mode.EDGE_TAB) {
                        delay = 33L;
                    } else if (transitioning || animCard) {
                        delay = 45L;
                    } else if (rctx.mode == Mode.PILL && rctx.media.playing) {
                        delay = 50L;
                    } else {
                        delay = 250L;
                    }
                }
                handler.postDelayed(this, delay);
            } else {
                tickerRunning = false;
            }
        }
    };

    public LiquidGlassOverlayView(Context ctx, AppPrefs prefs, HostCallbacks host) {
        super(ctx);
        this.prefs = prefs;
        this.host = host;
        this.audioManager = (AudioManager) ctx.getSystemService(Context.AUDIO_SERVICE);
        this.touchSlop = ViewConfiguration.get(ctx).getScaledTouchSlop();

        this.rctx = new OverlayRenderContext(ctx, prefs, audioManager, this::ensureTicker);
        this.bgRenderer = new OverlayBackgroundRenderer(rctx);
        this.chromeRenderer = new OverlayChromeRenderer(rctx);

        this.rctx.mode = prefs.inEdgeMode ? Mode.EDGE_TAB : Mode.PILL;
        this.returnToEdge = prefs.inEdgeMode;

        AppTheme initTheme = AppTheme.of(prefs.themeId);
        this.rctx.curAccent1 = initTheme.accent1;
        this.rctx.curAccent2 = initTheme.accent2;
        this.rctx.curAmbient = initTheme.baseRgb;
        this.targetAccent1 = initTheme.accent1;
        this.targetAccent2 = initTheme.accent2;
        this.targetAmbient = initTheme.baseRgb;
    }

    private float dp(float v) {
        return rctx.dp(v);
    }

    public Mode getMode() {
        return rctx.mode;
    }

    public int desiredWidthPx() {
        switch (rctx.mode) {
            case EDGE_TAB:
                return Math.round(dp(EDGE_W_DP));
            case PILL:
                return Math.round(dp(prefs.pillWidthDp()));
            default:
                return Math.round(dp(prefs.cardWidthDp));
        }
    }

    public int desiredHeightPx() {
        switch (rctx.mode) {
            case EDGE_TAB:
                return Math.round(dp(EDGE_H_DP));
            case PILL:
                return Math.round(dp(prefs.pillHeightDp()));
            default:
                return Math.round(dp(prefs.cardHeightDp));
        }
    }

    /**
     * Returns the exact bounding rectangle (in overlay-local px) covering the inline
     * Play/Pause + Next Pill buttons so OverlayService can attach a selective Ghost Mode proxy.
     */
    public boolean getPillControlsBoundsPx(android.graphics.Rect outBounds) {
        if (rctx.mode != Mode.PILL || !prefs.pillControls || !rctx.media.connected) {
            outBounds.setEmpty();
            return false;
        }
        // Compute deterministically even before the next onDraw pass
        float w = desiredWidthPx();
        float h = desiredHeightPx();
        boolean hasMiniBar = (rctx.media.durationMs > 0L);
        float contentCy = hasMiniBar ? (h * 0.5f - dp(0.9f)) : (h * 0.5f);
        float eqW = (prefs.pillSize == AppPrefs.SIZE_NANO) ? dp(10.5f) : dp(13f);
        float eqRight = w - dp(prefs.pillSize == AppPrefs.SIZE_NANO ? 5.5f : 6.5f);
        float eqLeft = eqRight - eqW;
        float btnSz;
        float btnGap;
        if (prefs.pillSize == AppPrefs.SIZE_NANO) {
            btnSz = dp(14.5f);
            btnGap = dp(2.0f);
        } else if (prefs.pillSize == AppPrefs.SIZE_MINI) {
            btnSz = dp(16.5f);
            btnGap = dp(2.5f);
        } else if (prefs.pillSize == AppPrefs.SIZE_LARGE) {
            btnSz = dp(20.0f);
            btnGap = dp(3.5f);
        } else {
            btnSz = dp(18.5f);
            btnGap = dp(3.0f);
        }
        float nextRight = eqLeft - dp(3.5f);
        float playLeft = nextRight - btnSz * 2f - btnGap;
        float pad = dp(2f);
        int left = Math.max(0, Math.floor(playLeft - pad) < 0 ? 0 : (int) Math.floor(playLeft - pad));
        int top = Math.max(0, (int) Math.floor(contentCy - btnSz * 0.5f - pad));
        int right = Math.min(Math.round(w), (int) Math.ceil(nextRight + pad));
        int bottom = Math.min(Math.round(h), (int) Math.ceil(contentCy + btnSz * 0.5f + pad));
        if (right <= left || bottom <= top) {
            outBounds.setEmpty();
            return false;
        }
        outBounds.set(left, top, right, bottom);
        return true;
    }

    public void setGhostMode(boolean ghost) {
        rctx.ghostMode = ghost;
        if (ghost && rctx.mode == Mode.CARD) {
            collapseToCompact();
        }
        invalidate();
    }

    public void setMediaState(MediaState state) {
        if (state == null) return;
        if (state.trackKey != null && !state.trackKey.equals(rctx.media.trackKey)) {
            rctx.marqueeStartMs = SystemClock.elapsedRealtime();
        }
        rctx.media = state;
        rctx.isAchromatic = state.isAchromatic;
        targetAccent1 = state.accent1;
        targetAccent2 = state.accent2;
        targetAmbient = state.ambient;
        ensureTicker();
        invalidate();
    }

    public void onExternalSizeChanged() {
        prefs.reload();
        rctx.shaders.invalidate();
        AppTheme th = AppTheme.of(prefs.themeId);
        if (prefs.tintLevel == AppPrefs.TINT_OFF) {
            targetAccent1 = th.accent1;
            targetAccent2 = th.accent2;
            targetAmbient = th.baseRgb;
        } else if (rctx.media.connected) {
            // Immediately restore cover palette when turning Tint ON or switching themes
            targetAccent1 = rctx.media.accent1;
            targetAccent2 = rctx.media.accent2;
            targetAmbient = rctx.media.ambient;
            rctx.isAchromatic = rctx.media.isAchromatic;
        }
        if (rctx.mode == Mode.PILL) {
            host.onRequestWindowResize(desiredWidthPx(), desiredHeightPx(), true);
        } else if (rctx.mode == Mode.CARD) {
            host.onResizeCardWindow(desiredWidthPx(), desiredHeightPx());
        }
        ensureTicker();
        invalidate();
    }

    public void collapseIfExpanded() {
        if (rctx.mode == Mode.CARD) {
            collapseToCompact();
        }
    }

    public void forceEdgeMode(boolean toEdge) {
        returnToEdge = toEdge;
        prefs.inEdgeMode = toEdge;
        prefs.save();
        rctx.mode = toEdge ? Mode.EDGE_TAB : Mode.PILL;
        host.onRequestWindowResize(desiredWidthPx(), desiredHeightPx(), false);
        ensureTicker();
        invalidate();
    }

    public void destroy() {
        handler.removeCallbacksAndMessages(null);
        tickerRunning = false;
        bgRenderer.releaseBgCache();
    }

    @Override
    protected void onDetachedFromWindow() {
        super.onDetachedFromWindow();
        bgRenderer.releaseBgCache();
    }

    private void ensureTicker() {
        if (!tickerRunning) {
            tickerRunning = true;
            handler.post(ticker);
        }
    }

    public void showToast(String text) {
        rctx.toastText = text;
        rctx.toastStartMs = SystemClock.elapsedRealtime();
        ensureTicker();
        invalidate();
    }

    private void expandToCard() {
        returnToEdge = (rctx.mode == Mode.EDGE_TAB);
        rctx.mode = Mode.CARD;
        host.onRequestWindowResize(desiredWidthPx(), desiredHeightPx(), true);
        playExpandTransition();
        resetAutoCollapse();
    }

    private void collapseToCompact() {
        handler.removeCallbacks(autoCollapseTask);
        rctx.mode = (returnToEdge && prefs.edgeSnapEnabled) ? Mode.EDGE_TAB : Mode.PILL;
        host.onRequestWindowResize(desiredWidthPx(), desiredHeightPx(), true);
        playExpandTransition();
    }

    private void openAppSettings() {
        collapseToCompact();
        host.onOpenAppSettings();
    }

    private void resetAutoCollapse() {
        handler.removeCallbacks(autoCollapseTask);
        if (rctx.mode == Mode.CARD) {
            handler.postDelayed(autoCollapseTask, 4200L);
        }
    }

    private void playExpandTransition() {
        rctx.expandAlpha = 0.2f;
        rctx.sheenProgress = 0f;
        ValueAnimator va = ValueAnimator.ofFloat(0f, 1f);
        va.setDuration(260L);
        va.setInterpolator(new DecelerateInterpolator(2.0f));
        va.addUpdateListener(anim -> {
            float v = (Float) anim.getAnimatedValue();
            rctx.expandAlpha = 0.2f + 0.8f * v;
            rctx.sheenProgress = (v < 0.99f) ? v : -1f;
            invalidate();
        });
        va.start();
        ensureTicker();
    }

    @Override
    protected void onVisibilityChanged(View changedView, int visibility) {
        super.onVisibilityChanged(changedView, visibility);
        if (visibility == VISIBLE) {
            ensureTicker();
        }
    }

    @Override
    public boolean onTouchEvent(MotionEvent ev) {
        if (rctx.ghostMode) return false;

        int action = ev.getActionMasked();
        if (action == MotionEvent.ACTION_OUTSIDE) {
            if (rctx.mode == Mode.CARD) {
                collapseToCompact();
            }
            return true;
        }

        float x = ev.getX();
        float y = ev.getY();
        float rx = ev.getRawX();
        float ry = ev.getRawY();

        switch (action) {
            case MotionEvent.ACTION_DOWN:
                downRawX = rx;
                downRawY = ry;
                lastRawX = rx;
                lastRawY = ry;
                isDragging = false;
                isResizing = false;
                activeSlider = HIT_NONE;

                if (rctx.mode == Mode.CARD) {
                    resetAutoCollapse();
                    int hit = hitTest(x, y);
                    if (hit == HIT_RESIZE_CORNER) {
                        isResizing = true;
                        resizeStartW = prefs.cardWidthDp;
                        resizeStartH = prefs.cardHeightDp;
                        handler.removeCallbacks(autoCollapseTask);
                        return true;
                    }
                    if (hit == HIT_PROGRESS || hit == HIT_VOLUME) {
                        activeSlider = hit;
                        applySlider(hit, x);
                        return true;
                    }
                }
                return true;

            case MotionEvent.ACTION_MOVE:
                if (isResizing) {
                    float dxDp = (rx - downRawX) / Math.max(0.5f, rctx.density);
                    float dyDp = (ry - downRawY) / Math.max(0.5f, rctx.density);
                    float newW = Math.max(AppPrefs.MIN_CARD_W_DP, Math.min(AppPrefs.MAX_CARD_W_DP, resizeStartW + dxDp));
                    float newH = Math.max(AppPrefs.MIN_CARD_H_DP, Math.min(AppPrefs.MAX_CARD_H_DP, resizeStartH + dyDp));
                    if (Math.abs(newW - prefs.cardWidthDp) >= 0.5f || Math.abs(newH - prefs.cardHeightDp) >= 0.5f) {
                        prefs.cardWidthDp = newW;
                        prefs.cardHeightDp = newH;
                        host.onResizeCardWindow(desiredWidthPx(), desiredHeightPx());
                        invalidate();
                    }
                    return true;
                }
                if (activeSlider != HIT_NONE) {
                    applySlider(activeSlider, x);
                    return true;
                }
                float totalDx = Math.abs(rx - downRawX);
                float totalDy = Math.abs(ry - downRawY);
                if (!prefs.lockPosition && (isDragging || totalDx > touchSlop || totalDy > touchSlop)) {
                    isDragging = true;
                    handler.removeCallbacks(autoCollapseTask);
                    if (pendingSingleTap != null) {
                        handler.removeCallbacks(pendingSingleTap);
                        pendingSingleTap = null;
                    }
                    int dx = Math.round(rx - lastRawX);
                    int dy = Math.round(ry - lastRawY);
                    host.onDragWindowBy(dx, dy);
                    lastRawX = rx;
                    lastRawY = ry;
                    return true;
                }
                return true;

            case MotionEvent.ACTION_UP:
            case MotionEvent.ACTION_CANCEL:
                if (isResizing) {
                    isResizing = false;
                    float moved = (float) Math.hypot(rx - downRawX, ry - downRawY);
                    if (action == MotionEvent.ACTION_UP && moved < touchSlop) {
                        long now = SystemClock.uptimeMillis();
                        if (now - lastResizeTapMs < 320L) {
                            lastResizeTapMs = 0L;
                            prefs.cardWidthDp = AppPrefs.DEFAULT_CARD_W_DP;
                            prefs.cardHeightDp = AppPrefs.DEFAULT_CARD_H_DP;
                            prefs.save();
                            host.onResizeCardWindow(desiredWidthPx(), desiredHeightPx());
                            showToast("Tamaño restablecido");
                        } else {
                            lastResizeTapMs = now;
                            showToast("Arrastra para ajustar");
                        }
                    } else {
                        prefs.save();
                        host.onPrefsChanged();
                    }
                    if (rctx.mode == Mode.CARD) resetAutoCollapse();
                    return true;
                }
                if (activeSlider != HIT_NONE) {
                    activeSlider = HIT_NONE;
                    resetAutoCollapse();
                    return true;
                }
                if (isDragging) {
                    isDragging = false;
                    host.onDragFinished(Math.round(rx));
                    if (rctx.mode == Mode.CARD) resetAutoCollapse();
                    return true;
                }
                if (action == MotionEvent.ACTION_UP) {
                    handleTap(x, y);
                }
                return true;
        }
        return super.onTouchEvent(ev);
    }

    private void handleTap(float x, float y) {
        if (rctx.mode == Mode.EDGE_TAB) {
            expandToCard();
            return;
        }
        if (rctx.mode == Mode.PILL) {
            // Immediate inline Play/Pause & Next buttons on all 4 Pill sizes (zero delay, no expand)
            if (prefs.pillControls && rctx.media.connected) {
                float pad = dp(2.5f);
                if (!rctx.rPillPlay.isEmpty()
                        && x >= rctx.rPillPlay.left - pad && x <= rctx.rPillPlay.right + pad
                        && y >= rctx.rPillPlay.top - pad && y <= rctx.rPillPlay.bottom + pad) {
                    if (pendingSingleTap != null) {
                        handler.removeCallbacks(pendingSingleTap);
                        pendingSingleTap = null;
                    }
                    boolean nextPlay = !rctx.media.playing;
                    MediaListenerService.playPause();
                    showToast(nextPlay ? "Play" : "Pausa");
                    return;
                }
                if (!rctx.rPillNext.isEmpty()
                        && x >= rctx.rPillNext.left - pad && x <= rctx.rPillNext.right + pad
                        && y >= rctx.rPillNext.top - pad && y <= rctx.rPillNext.bottom + pad) {
                    if (pendingSingleTap != null) {
                        handler.removeCallbacks(pendingSingleTap);
                        pendingSingleTap = null;
                    }
                    MediaListenerService.next();
                    showToast("Siguiente");
                    return;
                }
            }
            long now = SystemClock.uptimeMillis();
            if (now - lastPillTapMs < 240L && pendingSingleTap != null) {
                handler.removeCallbacks(pendingSingleTap);
                pendingSingleTap = null;
                lastPillTapMs = 0L;
                if (rctx.media.connected) {
                    boolean nextPlay = !rctx.media.playing;
                    MediaListenerService.playPause();
                    showToast(nextPlay ? "Play" : "Pausa");
                } else {
                    MediaListenerService.openActivePlayer(getContext());
                }
            } else {
                lastPillTapMs = now;
                pendingSingleTap = () -> {
                    pendingSingleTap = null;
                    expandToCard();
                };
                handler.postDelayed(pendingSingleTap, 220L);
            }
            return;
        }

        int hit = hitTest(x, y);
        resetAutoCollapse();
        switch (hit) {
            case HIT_ART:
            case HIT_OPEN_SPOTIFY:
                MediaListenerService.openActivePlayer(getContext());
                break;
            case HIT_GHOST:
                host.onToggleGhostMode();
                break;
            case HIT_SETTINGS:
                openAppSettings();
                break;
            case HIT_PREV:
                MediaListenerService.prev();
                break;
            case HIT_PLAY:
                MediaListenerService.playPause();
                break;
            case HIT_NEXT:
                MediaListenerService.next();
                break;
            case HIT_MUTE:
                toggleMute();
                break;
            default:
                collapseToCompact();
                break;
        }
    }

    private void applySlider(int slider, float x) {
        if (slider == HIT_PROGRESS) {
            if (rctx.media.connected && rctx.media.durationMs > 0L) {
                float r = OverlayDrawUtils.clamp01((x - rctx.rProgress.left) / Math.max(1f, rctx.rProgress.width()));
                long target = Math.round(r * rctx.media.durationMs);
                MediaListenerService.seekTo(target);
                MediaState m = rctx.media;
                rctx.media = new MediaState(
                        m.connected, m.title, m.artist, m.playing,
                        target, m.durationMs, SystemClock.elapsedRealtime(),
                        m.trackKey, m.artwork, m.accent1, m.accent2,
                        m.packageName, m.playerLabel, m.playbackSpeed
                );
                invalidate();
            }
        } else if (slider == HIT_VOLUME && audioManager != null) {
            float r = OverlayDrawUtils.clamp01((x - rctx.rVolume.left) / Math.max(1f, rctx.rVolume.width()));
            int max = audioManager.getStreamMaxVolume(AudioManager.STREAM_MUSIC);
            int target = Math.round(r * max);
            audioManager.setStreamVolume(AudioManager.STREAM_MUSIC, target, 0);
            showToast("Vol " + Math.round(r * 100f) + "%");
        }
    }

    private void toggleMute() {
        if (audioManager == null) return;
        int cur = audioManager.getStreamVolume(AudioManager.STREAM_MUSIC);
        if (cur > 0) {
            preMuteVol = cur;
            audioManager.setStreamVolume(AudioManager.STREAM_MUSIC, 0, 0);
            showToast("Silencio");
        } else {
            int max = audioManager.getStreamMaxVolume(AudioManager.STREAM_MUSIC);
            int restore = preMuteVol > 0 ? Math.min(preMuteVol, max) : Math.max(1, max / 2);
            audioManager.setStreamVolume(AudioManager.STREAM_MUSIC, restore, 0);
            showToast("Vol " + Math.round(restore * 100f / Math.max(1, max)) + "%");
        }
        invalidate();
    }

    private int hitTest(float x, float y) {
        if (rctx.mode == Mode.CARD && rctx.rResizeCorner.contains(x, y)) {
            return HIT_RESIZE_CORNER;
        }
        float topPad = dp(2f);
        if (x >= rctx.rGhost.left - topPad && x <= rctx.rGhost.right + topPad
                && y >= rctx.rGhost.top - topPad && y <= rctx.rGhost.bottom + topPad) {
            return HIT_GHOST;
        }
        if (x >= rctx.rSettings.left - topPad && x <= rctx.rSettings.right + topPad
                && y >= rctx.rSettings.top - topPad && y <= rctx.rSettings.bottom + topPad) {
            return HIT_SETTINGS;
        }
        if (rctx.rArt.contains(x, y)) return HIT_ART;
        if (rctx.media.connected && rctx.rProgress.contains(x, y)) return HIT_PROGRESS;
        if (rctx.media.connected) {
            if (rctx.rPrev.contains(x, y)) return HIT_PREV;
            if (rctx.rPlay.contains(x, y)) return HIT_PLAY;
            if (rctx.rNext.contains(x, y)) return HIT_NEXT;
        } else if (rctx.rOpenSpotify.contains(x, y)) {
            return HIT_OPEN_SPOTIFY;
        }
        if (rctx.rMute.contains(x, y)) return HIT_MUTE;
        if (rctx.rVolume.contains(x, y)) return HIT_VOLUME;
        return HIT_NONE;
    }

    @Override
    protected void onDraw(Canvas canvas) {
        super.onDraw(canvas);
        float w = getWidth();
        float h = getHeight();
        int iw = Math.round(w);
        int ih = Math.round(h);
        if (iw <= 2 || ih <= 2) return;

        AppTheme th = AppTheme.of(prefs.themeId);
        int c1 = rctx.effAccent1(th);
        int c2 = rctx.effAccent2(th);

        // 1–2b. Static offscreen shell background cache (already clipped to rounded shell on CPU canvas)
        bgRenderer.drawShellBackground(canvas, w, h, iw, ih, th, c1, c2);

        // 2c. Live animated theme background details (self-bounded inside shell — zero GPU clipPath stencil!)
        bgRenderer.drawLiveBackgroundAnimations(canvas, w, h, th, c1, c2);

        // 3. Foreground content
        rctx.marqueeNeeded = false;
        rctx.marqueeScrollingNow = false;
        if (rctx.mode == Mode.EDGE_TAB) {
            chromeRenderer.drawEdgeTab(canvas, w, h, th);
        } else if (rctx.mode == Mode.PILL) {
            chromeRenderer.drawPill(canvas, w, h, th);
        } else if (rctx.expandAlpha < 0.99f) {
            int contentSave = canvas.saveLayerAlpha(0f, 0f, w, h, Math.round(rctx.expandAlpha * 255f));
            chromeRenderer.drawCard(canvas, w, h, th);
            canvas.restoreToCount(contentSave);
        } else {
            chromeRenderer.drawCard(canvas, w, h, th);
        }

        // 4. Floating HUD toast
        if (rctx.toastText != null && rctx.mode != Mode.EDGE_TAB) {
            chromeRenderer.drawToast(canvas, w, h, th);
        }

        // 5–6. Specular Fresnel rim, Tokyo corner brackets, and expand sheen
        bgRenderer.drawRimAndSheen(canvas, w, h, th, c1, c2);
    }
}
