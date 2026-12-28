package com.frost343.spotifyglass;

import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.LinearGradient;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.RadialGradient;
import android.graphics.RectF;
import android.graphics.Shader;
import android.graphics.Typeface;
import android.media.AudioManager;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.text.TextPaint;
import android.text.TextUtils;
import android.view.HapticFeedbackConstants;
import android.view.MotionEvent;
import android.view.View;
import android.view.ViewConfiguration;

import java.util.Locale;

/**
 * Custom GPU-accelerated iOS 26 Liquid Glass Spotify overlay engineered for fullscreen mobile gaming.
 * Supports:
 * - EDGE_TAB (10x44dp Game Turbo handle flush to left/right edge)
 * - PILL (Nano 108x24dp / Mini 126x28dp / Normal 154x32dp)
 * - CARD (compact 234x108dp controller with seek & STREAM_MUSIC volume)
 * - SETTINGS (234x216dp inline Liquid Glass settings + Frost_343·v1.1.0 watermark)
 */
public class LiquidGlassOverlayView extends View {
    public enum Mode {
        EDGE_TAB,
        PILL,
        CARD,
        SETTINGS
    }

    public interface HostCallbacks {
        void onRequestWindowResize(int wPx, int hPx, boolean centerFromCurrent);
        void onDragWindowBy(int dx, int dy);
        void onDragFinished(int centerX);
        void onToggleGhostMode();
        void onHideOverlay();
        void onPrefsChanged();
    }

    private static final class SpringVal {
        float val;
        float vel;

        SpringVal(float v) {
            this.val = v;
        }

        void snap(float v) {
            this.val = v;
            this.vel = 0f;
        }

        void step(float target, float stiffness, float damping, float dt) {
            float rem = Math.max(0f, Math.min(0.05f, dt));
            while (rem > 0f) {
                float h = Math.min(0.008f, rem);
                float force = (target - val) * stiffness - vel * damping;
                vel += force * h;
                val += vel * h;
                rem -= h;
            }
            if (Math.abs(val - target) < 0.002f && Math.abs(vel) < 0.01f) {
                val = target;
                vel = 0f;
            }
        }

        boolean isSettled(float target) {
            return Math.abs(val - target) <= 0.002f && Math.abs(vel) <= 0.01f;
        }
    }

    private static final class Ripple {
        boolean active;
        float x, y, maxR, age, duration;
        int color;
    }

    private static final float EDGE_W_DP = 10f;
    private static final float EDGE_H_DP = 44f;
    private static final float CARD_W_DP = 234f;
    private static final float CARD_H_DP = 114f;
    private static final float SETTINGS_H_DP = 365f;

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
    private static final int HIT_OPACITY = 12;
    private static final int HIT_CHIP_BASE = 100;
    private static final int HIT_THEME_BASE = 200;

    private static final int CHIP_SIZE = 0;
    private static final int CHIP_TINT = 1;
    private static final int CHIP_LIGHT = 2;
    private static final int CHIP_EDGE = 3;
    private static final int CHIP_LOCK = 4;
    private static final int CHIP_AUTOHIDE = 5;
    private static final int CHIP_GHOST = 6;
    private static final int CHIP_FPS = 7;
    private static final int CHIP_HIDE = 8;

    private final AppPrefs prefs;
    private final HostCallbacks host;
    private final AudioManager audioManager;
    private final float density;
    private final int touchSlop;
    private final Handler handler = new Handler(Looper.getMainLooper());

    private MediaState media = MediaState.idle();
    private Mode mode = Mode.PILL;
    private boolean returnToEdge = false;
    private boolean ghostMode = false;

    // Animated visual state
    private int curAccent1 = ColorExtractor.DEFAULT_ACCENT1;
    private int curAccent2 = ColorExtractor.DEFAULT_ACCENT2;
    private int targetAccent1 = ColorExtractor.DEFAULT_ACCENT1;
    private int targetAccent2 = ColorExtractor.DEFAULT_ACCENT2;
    private float sheenProgress = -1f; // 0..1 while running
    private float expandAlpha = 1f;
    private final SpringVal expandSpring = new SpringVal(1f);
    private final SpringVal pressSpring = new SpringVal(1f);
    private int pressedHit = HIT_NONE;
    private float playMorphT = 0f;
    private float settingsGearT = 0f;
    private float prevKickT = 0f;
    private float nextKickT = 0f;
    private Bitmap prevArtwork = null;
    private float trackAnimT = 1f;
    private float trackSlideDir = 0f;
    private float themePulseT = 0f;
    private float touchX = 0f;
    private float touchY = 0f;
    private float touchGlintAlpha = 0f;
    private boolean touchingDown = false;
    private long lastTickMs = SystemClock.elapsedRealtime();
    private final Ripple[] ripples = new Ripple[4];
    private int rippleCursor = 0;
    private String toastText = null;
    private long toastStartMs = 0L;
    private long animStartMs = SystemClock.elapsedRealtime();

    private static final Typeface TF_BOLD = Typeface.create(Typeface.DEFAULT, Typeface.BOLD);
    private final Context appCtx;
    private Typeface tfMcRegular;
    private Typeface tfMcBold;
    private boolean mcFontAttempted = false;

    // Cached reusable paints & paths (zero allocations in steady-state onDraw)
    private final Paint fillPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Paint strokePaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Paint glowPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Paint artPaint = new Paint(Paint.ANTI_ALIAS_FLAG | Paint.FILTER_BITMAP_FLAG);
    private final TextPaint textPaint = new TextPaint(Paint.ANTI_ALIAS_FLAG);
    private final Path clipPath = new Path();
    private final Path iconPath = new Path();
    private final Path wavePath = new Path();
    private final RectF outerRect = new RectF();
    private final RectF innerRect = new RectF();
    private final RectF tmpRect = new RectF();

    // Cached shaders (rebuilt ONLY when size, mode, colors, or opacity change — zero per-frame allocations)
    private Shader cachedBgTint;
    private Shader cachedAurora1;
    private Shader cachedAurora2;
    private Shader cachedRim;
    private Shader cachedProgShader;
    private Shader cachedUnitGlowC1;
    private Shader cachedUnitGlowC2;
    private Shader cachedUnitWhiteGlow;
    private Shader cachedSheenShader;
    private float cachedSheenW = -1f;
    private float cachedSheenH = -1f;
    private int unitGlowC1Color = 0;
    private int unitGlowC2Color = 0;
    private float cachedProgW = -1f;
    private int cachedProgStart = 0;
    private int cachedProgEnd = 0;
    // Cached Astral Express (WARP_TRAIL) gradients — zero allocations per frame
    private Shader cachedWarpAura;
    private Shader cachedWarpCore;
    private Shader cachedWarpBeam;
    private Shader cachedWarpHull;
    private float cachedWarpTailX = -1f;
    private float cachedWarpBeamEnd = -1f;
    private float cachedWarpHullTop = -1f;
    private float cachedWarpHullBot = -1f;
    private int cachedWarpTrailC1 = 0;
    private int cachedWarpTrailC2 = 0;
    private int cachedWarpBeamC1 = 0;
    private int cachedWarpBeamC2 = 0;
    // Offscreen cache for static shell background (base fill + tint + aurora + theme architectural bg)
    private Bitmap bgCacheBitmap;
    private Canvas bgCacheCanvas;
    private int bgCacheW = -1;
    private int bgCacheH = -1;
    private Mode bgCacheMode = null;
    private int bgCacheEdgeSide = -1;
    private int bgCacheC1 = 0;
    private int bgCacheC2 = 0;
    private float bgCacheOp = -1f;
    private boolean bgCacheTint = false;
    private int bgCacheThemeId = -1;
    private final float[] edgeRadii = new float[8];
    private int shaderW = -1;
    private int shaderH = -1;
    private Mode shaderMode = null;
    private int shaderC1 = 0;
    private int shaderC2 = 0;
    private float shaderOp = -1f;
    private boolean shaderLight = false;
    private boolean shaderTint = false;
    private int shaderThemeId = -1;

    // Hit rects (in px)
    private final RectF rArt = new RectF();
    private final RectF rTitle = new RectF();
    private final RectF rGhost = new RectF();
    private final RectF rSettings = new RectF();
    private final RectF rProgress = new RectF();
    private final RectF rOpenSpotify = new RectF();
    private final RectF rPrev = new RectF();
    private final RectF rPlay = new RectF();
    private final RectF rNext = new RectF();
    private final RectF rMute = new RectF();
    private final RectF rVolume = new RectF();
    private final RectF rOpacity = new RectF();
    private final RectF[] rChips = new RectF[9];
    private final RectF[] rThemes = new RectF[AppTheme.COUNT];

    // Touch state
    private float downRawX, downRawY;
    private float lastRawX, lastRawY;
    private boolean isDragging = false;
    private int activeSlider = HIT_NONE;
    private int preMuteVol = -1;
    private long lastPillTapMs = 0L;
    private Runnable pendingSingleTap = null;
    private boolean tickerRunning = false;
    private long marqueeStartMs = SystemClock.elapsedRealtime();
    private boolean marqueeNeeded = false;
    private boolean marqueeScrollingNow = false;

    private final Runnable autoCollapseTask = () -> {
        if (mode == Mode.CARD) {
            collapseToCompact();
        }
    };

    private final Runnable ticker = new Runnable() {
        @Override
        public void run() {
            long now = SystemClock.elapsedRealtime();
            float dt = Math.max(0.004f, Math.min(0.05f, (now - lastTickMs) * 0.001f));
            lastTickMs = now;
            boolean keepGoing = false;
            boolean fastFx = false;
            if (isShown()) {
                if (media.connected && media.playing) keepGoing = true;
                if (marqueeNeeded && mode != Mode.EDGE_TAB) keepGoing = true;

                // Step Dynamic Island expand spring
                if (!expandSpring.isSettled(1f)) {
                    expandSpring.step(1f, 320f, 22f, dt);
                    expandAlpha = Math.max(0.25f, Math.min(1f, expandSpring.val));
                    sheenProgress = (expandSpring.val < 0.99f) ? Math.max(0f, Math.min(1f, expandSpring.val)) : -1f;
                    keepGoing = true;
                    fastFx = true;
                } else {
                    expandAlpha = 1f;
                    if (themePulseT <= 0.01f) sheenProgress = -1f;
                }

                // Step tactile press spring
                if (!pressSpring.isSettled(1f)) {
                    pressSpring.step(1f, 420f, 24f, dt);
                    keepGoing = true;
                    fastFx = true;
                } else if (!touchingDown) {
                    pressedHit = HIT_NONE;
                }

                // Play/Pause geometric morph & Settings gear rotation
                float targetPlay = (media.connected && media.playing) ? 1f : 0f;
                if (Math.abs(playMorphT - targetPlay) > 0.005f) {
                    playMorphT += (targetPlay - playMorphT) * (1f - (float) Math.exp(-20f * dt));
                    if (Math.abs(playMorphT - targetPlay) <= 0.005f) playMorphT = targetPlay;
                    keepGoing = true;
                    fastFx = true;
                }
                float targetGear = (mode == Mode.SETTINGS) ? 1f : 0f;
                if (Math.abs(settingsGearT - targetGear) > 0.005f) {
                    settingsGearT += (targetGear - settingsGearT) * (1f - (float) Math.exp(-16f * dt));
                    if (Math.abs(settingsGearT - targetGear) <= 0.005f) settingsGearT = targetGear;
                    keepGoing = true;
                    fastFx = true;
                }

                // Skip recoil kicks
                if (prevKickT > 0f) {
                    prevKickT = Math.max(0f, prevKickT - dt / 0.22f);
                    keepGoing = true;
                    fastFx = true;
                }
                if (nextKickT > 0f) {
                    nextKickT = Math.max(0f, nextKickT - dt / 0.22f);
                    keepGoing = true;
                    fastFx = true;
                }

                // Track / artwork crossfade
                if (trackAnimT < 1f) {
                    trackAnimT = Math.min(1f, trackAnimT + dt / 0.42f);
                    if (trackAnimT >= 1f) {
                        prevArtwork = null;
                        trackSlideDir = 0f;
                    }
                    keepGoing = true;
                    fastFx = true;
                }

                // Theme switch pulse & perimeter sheen sweep
                if (themePulseT > 0f) {
                    themePulseT = Math.max(0f, themePulseT - dt / 0.52f);
                    sheenProgress = (themePulseT > 0.01f) ? (1f - themePulseT) : -1f;
                    keepGoing = true;
                    fastFx = true;
                }

                // Touch-reactive Fresnel glint decay
                float targetGlint = touchingDown ? 1f : 0f;
                if (Math.abs(touchGlintAlpha - targetGlint) > 0.008f) {
                    touchGlintAlpha += (targetGlint - touchGlintAlpha) * (1f - (float) Math.exp(-14f * dt));
                    if (Math.abs(touchGlintAlpha - targetGlint) <= 0.008f) touchGlintAlpha = targetGlint;
                    keepGoing = true;
                    fastFx = true;
                }

                // Glass tap ripples
                for (int i = 0; i < ripples.length; i++) {
                    Ripple rp = ripples[i];
                    if (rp.active) {
                        rp.age += dt;
                        if (rp.age >= rp.duration) {
                            rp.active = false;
                        } else {
                            keepGoing = true;
                            fastFx = true;
                        }
                    }
                }

                if (toastText != null) {
                    if (now - toastStartMs >= 1200L) {
                        toastText = null;
                    } else {
                        keepGoing = true;
                    }
                }
                if (curAccent1 != targetAccent1 || curAccent2 != targetAccent2) {
                    curAccent1 = stepColor(curAccent1, targetAccent1, 0.22f);
                    curAccent2 = stepColor(curAccent2, targetAccent2, 0.22f);
                    keepGoing = true;
                }
                invalidate();
            }
            if (keepGoing) {
                long delay;
                boolean animCard = (mode == Mode.CARD && media.playing
                        && (AppTheme.of(prefs.themeId).progress == AppTheme.ProgressStyle.HYPER_WAVE
                        || AppTheme.of(prefs.themeId).progress == AppTheme.ProgressStyle.WARP_TRAIL));
                boolean transitioning = fastFx || (toastText != null || curAccent1 != targetAccent1 || curAccent2 != targetAccent2);
                if (prefs.fpsMode == AppPrefs.FPS_ECO) {
                    if (transitioning) {
                        delay = 65L;
                    } else if (marqueeScrollingNow && mode != Mode.EDGE_TAB) {
                        delay = 83L;
                    } else if ((mode == Mode.PILL && media.playing) || animCard) {
                        delay = 110L;
                    } else {
                        delay = 143L;
                    }
                } else if (prefs.fpsMode == AppPrefs.FPS_HIGH) {
                    if (transitioning || (marqueeScrollingNow && mode != Mode.EDGE_TAB)) {
                        delay = 16L;
                    } else if (animCard || (mode != Mode.EDGE_TAB && media.playing)) {
                        delay = 24L;
                    } else {
                        delay = 33L;
                    }
                } else {
                    if (transitioning || (marqueeScrollingNow && mode != Mode.EDGE_TAB)) {
                        delay = 33L;
                    } else if (animCard || (mode != Mode.EDGE_TAB && media.playing)) {
                        delay = 42L;
                    } else {
                        delay = 50L;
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
        this.density = ctx.getResources().getDisplayMetrics().density;
        this.appCtx = ctx.getApplicationContext();
        this.touchSlop = ViewConfiguration.get(ctx).getScaledTouchSlop();

        this.mode = prefs.inEdgeMode ? Mode.EDGE_TAB : Mode.PILL;
        this.returnToEdge = prefs.inEdgeMode;

        strokePaint.setStyle(Paint.Style.STROKE);
        strokePaint.setStrokeCap(Paint.Cap.ROUND);
        strokePaint.setStrokeJoin(Paint.Join.ROUND);

        for (int i = 0; i < rChips.length; i++) {
            rChips[i] = new RectF();
        }
        for (int i = 0; i < rThemes.length; i++) {
            rThemes[i] = new RectF();
        }
        for (int i = 0; i < ripples.length; i++) {
            ripples[i] = new Ripple();
        }
        AppTheme initTheme = AppTheme.of(prefs.themeId);
        this.curAccent1 = initTheme.accent1;
        this.curAccent2 = initTheme.accent2;
        this.targetAccent1 = initTheme.accent1;
        this.targetAccent2 = initTheme.accent2;
    }

    private void spawnRipple(float x, float y, float maxR, int color) {
        Ripple rp = ripples[rippleCursor];
        rp.active = true;
        rp.x = x;
        rp.y = y;
        rp.maxR = Math.max(dp(14f), maxR);
        rp.age = 0f;
        rp.duration = 0.44f;
        rp.color = color;
        rippleCursor = (rippleCursor + 1) % ripples.length;
        ensureTicker();
    }

    private float dp(float v) {
        return v * density;
    }

    public Mode getMode() {
        return mode;
    }

    public int desiredWidthPx() {
        switch (mode) {
            case EDGE_TAB:
                return Math.round(dp(EDGE_W_DP));
            case PILL:
                return Math.round(dp(prefs.pillWidthDp()));
            default:
                return Math.round(dp(CARD_W_DP));
        }
    }

    public int desiredHeightPx() {
        switch (mode) {
            case EDGE_TAB:
                return Math.round(dp(EDGE_H_DP));
            case PILL:
                return Math.round(dp(prefs.pillHeightDp()));
            case CARD:
                return Math.round(dp(CARD_H_DP));
            default:
                return Math.round(dp(SETTINGS_H_DP));
        }
    }

    public void setGhostMode(boolean ghost) {
        this.ghostMode = ghost;
        if (ghost && (mode == Mode.CARD || mode == Mode.SETTINGS)) {
            collapseToCompact();
        }
        invalidate();
    }

    public void setMediaState(MediaState state) {
        if (state == null) return;
        boolean trackChanged = (state.trackKey != null && !state.trackKey.equals(this.media.trackKey));
        boolean artArrived = (!trackChanged && state.artwork != null && state.artwork != this.media.artwork);
        if (trackChanged) {
            marqueeStartMs = SystemClock.elapsedRealtime();
            if (this.media.artwork != null && !this.media.artwork.isRecycled()) {
                prevArtwork = this.media.artwork;
            }
            trackAnimT = 0f;
            if (Math.abs(trackSlideDir) < 0.1f) trackSlideDir = 1f;
        } else if (artArrived && trackAnimT > 0.35f) {
            if (this.media.artwork != null && !this.media.artwork.isRecycled()) {
                prevArtwork = this.media.artwork;
            }
            trackAnimT = 0f;
            trackSlideDir = 0f;
        }
        this.media = state;
        targetAccent1 = state.accent1;
        targetAccent2 = state.accent2;
        ensureTicker();
        invalidate();
    }

    public void onExternalSizeChanged() {
        prefs.reload();
        shaderThemeId = -1;
        AppTheme th = AppTheme.of(prefs.themeId);
        if (!prefs.adaptiveTint) {
            targetAccent1 = th.accent1;
            targetAccent2 = th.accent2;
        }
        if (mode == Mode.PILL) {
            host.onRequestWindowResize(desiredWidthPx(), desiredHeightPx(), true);
        }
        ensureTicker();
        invalidate();
    }

    public void collapseIfExpanded() {
        if (mode == Mode.CARD || mode == Mode.SETTINGS) {
            collapseToCompact();
        }
    }

    public void forceEdgeMode(boolean toEdge) {
        returnToEdge = toEdge;
        prefs.inEdgeMode = toEdge;
        prefs.save();
        mode = toEdge ? Mode.EDGE_TAB : Mode.PILL;
        host.onRequestWindowResize(desiredWidthPx(), desiredHeightPx(), false);
        ensureTicker();
        invalidate();
    }

    public void destroy() {
        handler.removeCallbacksAndMessages(null);
        tickerRunning = false;
        prevArtwork = null;
        releaseBgCache();
    }

    @Override
    protected void onDetachedFromWindow() {
        super.onDetachedFromWindow();
        releaseBgCache();
    }

    private void releaseBgCache() {
        if (bgCacheBitmap != null) {
            if (!bgCacheBitmap.isRecycled()) {
                bgCacheBitmap.recycle();
            }
            bgCacheBitmap = null;
        }
        bgCacheCanvas = null;
        bgCacheW = -1;
        bgCacheH = -1;
    }

    private void ensureTicker() {
        if (!tickerRunning) {
            tickerRunning = true;
            lastTickMs = SystemClock.elapsedRealtime();
            handler.post(ticker);
        }
    }

    public void showToast(String text) {
        this.toastText = text;
        this.toastStartMs = SystemClock.elapsedRealtime();
        ensureTicker();
        invalidate();
    }

    private void expandToCard() {
        returnToEdge = (mode == Mode.EDGE_TAB);
        mode = Mode.CARD;
        performHapticFeedback(HapticFeedbackConstants.CLOCK_TICK);
        host.onRequestWindowResize(desiredWidthPx(), desiredHeightPx(), true);
        playExpandTransition();
        resetAutoCollapse();
    }

    private void collapseToCompact() {
        handler.removeCallbacks(autoCollapseTask);
        mode = (returnToEdge && prefs.edgeSnapEnabled) ? Mode.EDGE_TAB : Mode.PILL;
        performHapticFeedback(HapticFeedbackConstants.CLOCK_TICK);
        host.onRequestWindowResize(desiredWidthPx(), desiredHeightPx(), true);
        playExpandTransition();
    }

    private void toggleSettings() {
        if (mode == Mode.SETTINGS) {
            mode = Mode.CARD;
            resetAutoCollapse();
        } else {
            mode = Mode.SETTINGS;
            handler.removeCallbacks(autoCollapseTask);
        }
        performHapticFeedback(HapticFeedbackConstants.CLOCK_TICK);
        host.onRequestWindowResize(desiredWidthPx(), desiredHeightPx(), true);
        playExpandTransition();
    }

    private void resetAutoCollapse() {
        handler.removeCallbacks(autoCollapseTask);
        if (mode == Mode.CARD) {
            handler.postDelayed(autoCollapseTask, 4200L);
        }
    }

    private void playExpandTransition() {
        expandSpring.val = 0.0f;
        expandSpring.vel = 2.8f;
        expandAlpha = 0.25f;
        sheenProgress = 0f;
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
        if (ghostMode) return false;

        int action = ev.getActionMasked();
        if (action == MotionEvent.ACTION_OUTSIDE) {
            if (mode == Mode.CARD || mode == Mode.SETTINGS) {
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
                touchX = x;
                touchY = y;
                touchingDown = true;
                touchGlintAlpha = Math.max(touchGlintAlpha, 0.85f);
                isDragging = false;
                activeSlider = HIT_NONE;

                if (mode == Mode.CARD || mode == Mode.SETTINGS) {
                    resetAutoCollapse();
                    int hit = hitTest(x, y);
                    if (hit == HIT_PROGRESS || hit == HIT_VOLUME || hit == HIT_OPACITY) {
                        activeSlider = hit;
                        applySlider(hit, x);
                        ensureTicker();
                        return true;
                    }
                    if (hit != HIT_NONE) {
                        pressedHit = hit;
                        pressSpring.val = 0.90f;
                        pressSpring.vel = -0.6f;
                    }
                }
                ensureTicker();
                return true;

            case MotionEvent.ACTION_MOVE:
                touchX = x;
                touchY = y;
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
                touchingDown = false;
                if (activeSlider != HIT_NONE) {
                    activeSlider = HIT_NONE;
                    resetAutoCollapse();
                    invalidate();
                    return true;
                }
                if (isDragging) {
                    isDragging = false;
                    host.onDragFinished(Math.round(rx));
                    if (mode == Mode.CARD) resetAutoCollapse();
                    return true;
                }
                if (action == MotionEvent.ACTION_UP) {
                    handleTap(x, y);
                }
                ensureTicker();
                return true;
        }
        return super.onTouchEvent(ev);
    }

    private void handleTap(float x, float y) {
        if (mode == Mode.EDGE_TAB) {
            expandToCard();
            return;
        }
        if (mode == Mode.PILL) {
            spawnRipple(x, y, dp(42f), effAccent1(AppTheme.of(prefs.themeId)));
            long now = SystemClock.uptimeMillis();
            if (now - lastPillTapMs < 240L && pendingSingleTap != null) {
                handler.removeCallbacks(pendingSingleTap);
                pendingSingleTap = null;
                lastPillTapMs = 0L;
                // Double tap -> instant Play / Pause!
                if (media.connected) {
                    boolean nextPlay = !media.playing;
                    MediaListenerService.playPause();
                    performHapticFeedback(HapticFeedbackConstants.CLOCK_TICK);
                    showToast(nextPlay ? "Play" : "Pausa");
                } else {
                    MediaListenerService.openSpotify(getContext());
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

        // CARD / SETTINGS taps
        AppTheme th = AppTheme.of(prefs.themeId);
        int hit = hitTest(x, y);
        resetAutoCollapse();
        if (hit != HIT_NONE) {
            performHapticFeedback(HapticFeedbackConstants.CLOCK_TICK);
            spawnRipple(x, y, hit >= HIT_CHIP_BASE ? dp(34f) : dp(26f), effAccent1(th));
            pressSpring.val = 0.89f;
            pressSpring.vel = 2.4f;
        }
        switch (hit) {
            case HIT_ART:
            case HIT_OPEN_SPOTIFY:
                MediaListenerService.openSpotify(getContext());
                break;
            case HIT_GHOST:
                host.onToggleGhostMode();
                break;
            case HIT_SETTINGS:
                toggleSettings();
                break;
            case HIT_PREV:
                prevKickT = 1f;
                trackSlideDir = -1f;
                MediaListenerService.prev();
                break;
            case HIT_PLAY:
                MediaListenerService.playPause();
                break;
            case HIT_NEXT:
                nextKickT = 1f;
                trackSlideDir = 1f;
                MediaListenerService.next();
                break;
            case HIT_MUTE:
                toggleMute();
                break;
            default:
                if (hit >= HIT_THEME_BASE) {
                    applyTheme(hit - HIT_THEME_BASE);
                } else if (hit >= HIT_CHIP_BASE) {
                    handleChip(hit - HIT_CHIP_BASE);
                } else {
                    collapseToCompact();
                }
                break;
        }
    }

    private void applyTheme(int id) {
        AppTheme th = AppTheme.of(id);
        prefs.themeId = th.id;
        prefs.lightGlass = th.isLight;
        prefs.save();
        if (!prefs.adaptiveTint) {
            targetAccent1 = th.accent1;
            targetAccent2 = th.accent2;
        }
        shaderThemeId = -1;
        themePulseT = 1f;
        sheenProgress = 0f;
        showToast("Tema: " + th.label);
        host.onPrefsChanged();
        ensureTicker();
        invalidate();
    }

    private int effAccent1(AppTheme th) {
        return prefs.adaptiveTint ? curAccent1 : th.accent1;
    }

    private int effAccent2(AppTheme th) {
        return prefs.adaptiveTint ? curAccent2 : th.accent2;
    }

    private void handleChip(int chipId) {
        switch (chipId) {
            case CHIP_SIZE:
                prefs.pillSize = (prefs.pillSize + 1) % 3;
                prefs.save();
                showToast("Pill: " + prefs.pillSizeLabel());
                break;
            case CHIP_TINT:
                prefs.adaptiveTint = !prefs.adaptiveTint;
                prefs.save();
                break;
            case CHIP_LIGHT:
                applyTheme(prefs.themeId == AppTheme.LIQUID_LIGHT ? AppTheme.LIQUID_DARK : AppTheme.LIQUID_LIGHT);
                return;
            case CHIP_EDGE:
                prefs.edgeSnapEnabled = !prefs.edgeSnapEnabled;
                if (!prefs.edgeSnapEnabled) {
                    prefs.inEdgeMode = false;
                    returnToEdge = false;
                }
                prefs.save();
                break;
            case CHIP_LOCK:
                prefs.lockPosition = !prefs.lockPosition;
                prefs.save();
                showToast(prefs.lockPosition ? "Pos. fija" : "Pos. libre");
                break;
            case CHIP_AUTOHIDE:
                prefs.autoHideIdle = !prefs.autoHideIdle;
                prefs.save();
                break;
            case CHIP_GHOST:
                host.onToggleGhostMode();
                return;
            case CHIP_FPS:
                prefs.fpsMode = (prefs.fpsMode + 1) % 3;
                prefs.save();
                showToast("FPS: " + prefs.fpsModeLabel());
                ensureTicker();
                break;
            case CHIP_HIDE:
                host.onHideOverlay();
                return;
        }
        host.onPrefsChanged();
        invalidate();
    }

    private void applySlider(int slider, float x) {
        if (slider == HIT_PROGRESS) {
            if (media.connected && media.durationMs > 0L) {
                float r = clamp01((x - rProgress.left) / Math.max(1f, rProgress.width()));
                long target = Math.round(r * media.durationMs);
                MediaListenerService.seekTo(target);
                media = new MediaState(
                        media.connected, media.title, media.artist, media.playing,
                        target, media.durationMs, SystemClock.elapsedRealtime(),
                        media.trackKey, media.artwork, media.accent1, media.accent2
                );
                invalidate();
            }
        } else if (slider == HIT_VOLUME && audioManager != null) {
            float r = clamp01((x - rVolume.left) / Math.max(1f, rVolume.width()));
            int max = audioManager.getStreamMaxVolume(AudioManager.STREAM_MUSIC);
            int target = Math.round(r * max);
            audioManager.setStreamVolume(AudioManager.STREAM_MUSIC, target, 0);
            showToast("Vol " + Math.round(r * 100f) + "%");
        } else if (slider == HIT_OPACITY) {
            float r = clamp01((x - rOpacity.left) / Math.max(1f, rOpacity.width()));
            prefs.opacity = 0.10f + r * 0.85f;
            prefs.save();
            host.onPrefsChanged();
            invalidate();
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
        if (rGhost.contains(x, y)) return HIT_GHOST;
        if (rSettings.contains(x, y)) return HIT_SETTINGS;
        if (rArt.contains(x, y)) return HIT_ART;
        if (media.connected && rProgress.contains(x, y)) return HIT_PROGRESS;
        if (media.connected) {
            if (rPrev.contains(x, y)) return HIT_PREV;
            if (rPlay.contains(x, y)) return HIT_PLAY;
            if (rNext.contains(x, y)) return HIT_NEXT;
        } else if (rOpenSpotify.contains(x, y)) {
            return HIT_OPEN_SPOTIFY;
        }
        if (rMute.contains(x, y)) return HIT_MUTE;
        if (rVolume.contains(x, y)) return HIT_VOLUME;
        if (mode == Mode.SETTINGS) {
            if (rOpacity.contains(x, y)) return HIT_OPACITY;
            for (int i = 0; i < rChips.length; i++) {
                if (rChips[i].contains(x, y)) return HIT_CHIP_BASE + i;
            }
            for (int i = 0; i < rThemes.length; i++) {
                if (rThemes[i].contains(x, y)) return HIT_THEME_BASE + i;
            }
        }
        return HIT_NONE;
    }

    private void ensureShaders(float w, float h, float op, AppTheme th, boolean tint) {
        int iw = Math.round(w);
        int ih = Math.round(h);
        int c1 = effAccent1(th);
        int c2 = effAccent2(th);
        if (iw == shaderW && ih == shaderH && mode == shaderMode
                && c1 == shaderC1 && c2 == shaderC2
                && Math.abs(op - shaderOp) < 0.005f
                && th.isLight == shaderLight && tint == shaderTint
                && th.id == shaderThemeId) {
            return;
        }
        shaderW = iw;
        shaderH = ih;
        shaderMode = mode;
        shaderC1 = c1;
        shaderC2 = c2;
        shaderOp = op;
        shaderLight = th.isLight;
        shaderTint = tint;
        shaderThemeId = th.id;

        float ts = th.tintScale;
        cachedBgTint = null;
        cachedAurora1 = null;
        cachedAurora2 = null;

        if (th.bg == AppTheme.BgStyle.STEALTH) {
            if (tint && mode != Mode.EDGE_TAB) {
                cachedAurora1 = new RadialGradient(
                        dp(28f), dp(24f), Math.max(w * 0.35f, 10f),
                        new int[]{withAlpha(c1, 0.09f), Color.TRANSPARENT},
                        null, Shader.TileMode.CLAMP
                );
            }
        } else if (th.bg == AppTheme.BgStyle.HORIZON) {
            cachedBgTint = new LinearGradient(
                    0f, 0f, 0f, h,
                    new int[]{withAlpha(c1, 0.34f * ts), withAlpha(lerpColor(c1, c2, 0.5f), 0.14f * ts), withAlpha(c2, 0.26f * ts)},
                    new float[]{0f, 0.55f, 1f},
                    Shader.TileMode.CLAMP
            );
            if (mode != Mode.EDGE_TAB) {
                cachedAurora1 = new RadialGradient(
                        w * 0.5f, 0f, Math.max(w * 0.58f, 10f),
                        new int[]{withAlpha(c2, 0.40f * ts), withAlpha(c1, 0.16f * ts), Color.TRANSPARENT},
                        new float[]{0f, 0.55f, 1f},
                        Shader.TileMode.CLAMP
                );
            }
        } else if (th.bg == AppTheme.BgStyle.VINYL_DECK) {
            cachedBgTint = new LinearGradient(
                    0f, 0f, 0f, h,
                    new int[]{withAlpha(c1, 0.22f * ts), withAlpha(c2, 0.08f * ts), rgba(6, 12, 8, 0.36f)},
                    new float[]{0f, 0.45f, 1f},
                    Shader.TileMode.CLAMP
            );
            if (mode != Mode.EDGE_TAB) {
                cachedAurora1 = new RadialGradient(
                        dp(30f), dp(26f), Math.max(w * 0.42f, 10f),
                        new int[]{withAlpha(c1, 0.30f * ts), Color.TRANSPARENT},
                        null, Shader.TileMode.CLAMP
                );
            }
        } else if (th.bg == AppTheme.BgStyle.VINTAGE_DECK) {
            cachedBgTint = new LinearGradient(
                    0f, 0f, 0f, h,
                    new int[]{withAlpha(c1, 0.16f * ts), withAlpha(c2, 0.08f * ts), rgba(12, 8, 5, 0.44f)},
                    new float[]{0f, 0.5f, 1f},
                    Shader.TileMode.CLAMP
            );
        } else if (th.bg == AppTheme.BgStyle.AERO_GLASS) {
            cachedBgTint = new LinearGradient(
                    0f, 0f, 0f, h,
                    new int[]{withAlpha(c1, 0.26f * ts), withAlpha(c2, 0.18f * ts), rgba(12, 40, 66, 0.20f)},
                    new float[]{0f, 0.48f, 1f},
                    Shader.TileMode.CLAMP
            );
        } else if (th.bg == AppTheme.BgStyle.WHATSAPP) {
            cachedBgTint = new LinearGradient(
                    0f, 0f, 0f, h,
                    new int[]{rgba(0, 92, 75, 0.28f * ts), rgba(10, 20, 26, 0.35f)},
                    null,
                    Shader.TileMode.CLAMP
            );
        } else if (th.bg == AppTheme.BgStyle.YT_MUSIC) {
            cachedBgTint = new LinearGradient(
                    0f, 0f, 0f, h,
                    new int[]{rgba(36, 8, 15, 0.34f * ts), rgba(8, 8, 10, 0.48f)},
                    null,
                    Shader.TileMode.CLAMP
            );
            if (mode != Mode.EDGE_TAB) {
                cachedAurora1 = new RadialGradient(
                        dp(30f), dp(26f), Math.max(w * 0.45f, 10f),
                        new int[]{withAlpha(c1, 0.26f * ts), Color.TRANSPARENT},
                        null, Shader.TileMode.CLAMP
                );
            }
        } else if (th.bg == AppTheme.BgStyle.SILVER_FILIGREE) {
            cachedBgTint = new LinearGradient(
                    0f, 0f, 0f, h,
                    new int[]{rgba(46, 56, 77, 0.36f * ts), rgba(13, 15, 26, 0.46f)},
                    null,
                    Shader.TileMode.CLAMP
            );
            if (mode != Mode.EDGE_TAB) {
                cachedAurora1 = new RadialGradient(
                        dp(30f), dp(26f), Math.max(w * 0.44f, 10f),
                        new int[]{withAlpha(c2, 0.22f * ts), Color.TRANSPARENT},
                        null, Shader.TileMode.CLAMP
                );
            }
        } else if (th.bg == AppTheme.BgStyle.ZZZ_STREET) {
            cachedBgTint = new LinearGradient(
                    0f, 0f, 0f, h,
                    new int[]{rgba(36, 36, 38, 0.34f), rgba(13, 13, 15, 0.48f)},
                    null,
                    Shader.TileMode.CLAMP
            );
        } else if (th.bg == AppTheme.BgStyle.ASTRAL_EXPRESS) {
            cachedBgTint = new LinearGradient(
                    0f, 0f, 0f, h,
                    new int[]{rgba(20, 36, 71, 0.42f * ts), rgba(8, 13, 31, 0.50f)},
                    null,
                    Shader.TileMode.CLAMP
            );
            if (mode != Mode.EDGE_TAB) {
                cachedAurora1 = new RadialGradient(
                        dp(34f), dp(24f), Math.max(w * 0.48f, 10f),
                        new int[]{withAlpha(c2, 0.24f * ts), withAlpha(c1, 0.12f * ts), Color.TRANSPARENT},
                        new float[]{0f, 0.55f, 1f}, Shader.TileMode.CLAMP
                );
            }
        } else if (th.bg == AppTheme.BgStyle.DISCORD_CLIENT) {
            cachedBgTint = new LinearGradient(
                    0f, 0f, 0f, h,
                    new int[]{rgba(51, 54, 59, 0.22f), rgba(31, 31, 33, 0.34f)},
                    null,
                    Shader.TileMode.CLAMP
            );
        } else if (th.bg == AppTheme.BgStyle.MINECRAFT_GUI) {
            cachedBgTint = new LinearGradient(
                    0f, 0f, 0f, h,
                    new int[]{rgba(44, 44, 48, 0.40f), rgba(24, 24, 28, 0.56f)},
                    null,
                    Shader.TileMode.CLAMP
            );
        } else if (th.bg == AppTheme.BgStyle.TACTICAL_HUD) {
            cachedBgTint = new LinearGradient(
                    0f, 0f, 0f, h,
                    new int[]{rgba(28, 36, 31, 0.36f), rgba(13, 15, 13, 0.50f)},
                    null,
                    Shader.TileMode.CLAMP
            );
        } else if (th.bg == AppTheme.BgStyle.LIFE_HUD) {
            cachedBgTint = new LinearGradient(
                    0f, 0f, 0f, h,
                    new int[]{rgba(245, 251, 255, 0.56f), rgba(224, 240, 252, 0.66f)},
                    null,
                    Shader.TileMode.CLAMP
            );
            if (mode != Mode.EDGE_TAB) {
                cachedAurora1 = new RadialGradient(
                        w * 0.80f, h * 0.28f, Math.max(w * 0.42f, 10f),
                        new int[]{withAlpha(c1, 0.20f * ts), Color.TRANSPARENT},
                        new float[]{0f, 1f}, Shader.TileMode.CLAMP
                );
            }
        } else if (th.bg == AppTheme.BgStyle.MYTHIC_CREST) {
            cachedBgTint = new LinearGradient(
                    0f, 0f, 0f, h,
                    new int[]{rgba(28, 20, 51, 0.66f), rgba(13, 10, 26, 0.80f)},
                    null,
                    Shader.TileMode.CLAMP
            );
            if (mode != Mode.EDGE_TAB) {
                cachedAurora1 = new RadialGradient(
                        w * 0.84f, h * 0.22f, Math.max(w * 0.44f, 10f),
                        new int[]{withAlpha(c2, 0.24f * ts), Color.TRANSPARENT},
                        new float[]{0f, 1f}, Shader.TileMode.CLAMP
                );
                cachedAurora2 = new RadialGradient(
                        w * 0.18f, h * 0.82f, Math.max(w * 0.44f, 10f),
                        new int[]{withAlpha(c1, 0.18f * ts), Color.TRANSPARENT},
                        new float[]{0f, 1f}, Shader.TileMode.CLAMP
                );
            }
        } else if (th.bg == AppTheme.BgStyle.HYPER_OS) {
            cachedBgTint = new LinearGradient(
                    0f, 0f, w, h,
                    new int[]{withAlpha(c1, 0.24f * ts), withAlpha(c2, 0.08f * ts), rgba(14, 15, 20, 0.28f)},
                    new float[]{0f, 0.45f, 1f},
                    Shader.TileMode.CLAMP
            );
            if (mode != Mode.EDGE_TAB) {
                cachedAurora1 = new RadialGradient(
                        dp(32f), dp(24f), Math.max(w * 0.46f, 10f),
                        new int[]{withAlpha(c1, 0.30f * ts), Color.TRANSPARENT},
                        null, Shader.TileMode.CLAMP
                );
            }
        } else {
            float a1 = (th.isLight ? (0.20f + op * 0.18f) : (0.24f + op * 0.24f)) * ts;
            float aMid = (th.isLight ? 0.08f : 0.10f) * ts;
            float a2 = (th.isLight ? (0.16f + op * 0.14f) : (0.19f + op * 0.18f)) * ts;
            cachedBgTint = new LinearGradient(
                    0f, 0f, w, h,
                    new int[]{withAlpha(c1, a1), withAlpha(lerpColor(c1, c2, 0.5f), aMid), withAlpha(c2, a2)},
                    new float[]{0f, 0.5f, 1f},
                    Shader.TileMode.CLAMP
            );
            if (mode != Mode.EDGE_TAB && (th.bg == AppTheme.BgStyle.AURORA || th.bg == AppTheme.BgStyle.BENTO)) {
                cachedAurora1 = new RadialGradient(
                        w * 0.18f, h * 0.30f, Math.max(w * 0.55f, 10f),
                        new int[]{withAlpha(c1, 0.32f * ts), Color.TRANSPARENT},
                        null, Shader.TileMode.CLAMP
                );
                cachedAurora2 = new RadialGradient(
                        w * 0.85f, h * 0.78f, Math.max(w * 0.52f, 10f),
                        new int[]{withAlpha(c2, 0.26f * ts), Color.TRANSPARENT},
                        null, Shader.TileMode.CLAMP
                );
            }
        }

        int[] rimColors = (tint || ts > 0.5f)
                ? new int[]{rgba(255, 255, 255, 0.94f), withAlpha(c1, 0.72f), rgba(255, 255, 255, 0.10f), withAlpha(c2, 0.56f), rgba(255, 255, 255, 0.84f)}
                : new int[]{rgba(255, 255, 255, 0.92f), th.rimMidHi, rgba(255, 255, 255, 0.08f), th.rimMidLo, rgba(255, 255, 255, 0.82f)};
        cachedRim = new LinearGradient(
                0f, 0f, w, h, rimColors,
                new float[]{0f, 0.18f, 0.44f, 0.74f, 1f},
                Shader.TileMode.CLAMP
        );
    }

    @Override
    protected void onDraw(Canvas canvas) {
        super.onDraw(canvas);
        float w = getWidth();
        float h = getHeight();
        int iw = Math.round(w);
        int ih = Math.round(h);
        if (iw <= 2 || ih <= 2) return;

        float op = prefs.opacity;
        AppTheme th = AppTheme.of(prefs.themeId);
        boolean tint = prefs.adaptiveTint;
        int c1 = effAccent1(th);
        int c2 = effAccent2(th);
        ensureShaders(w, h, op, th, tint);

        float corner;
        if (mode == Mode.EDGE_TAB) {
            corner = dp(5f);
        } else if (mode == Mode.PILL) {
            corner = Math.min(h * 0.5f, dp(th.pillRadiusDp));
        } else {
            corner = dp(th.cardRadiusDp);
        }

        outerRect.set(dp(0.8f), dp(0.8f), w - dp(0.8f), h - dp(0.8f));
        innerRect.set(dp(1.6f), dp(1.6f), w - dp(1.6f), h - dp(1.6f));

        // ── Shell Clip ──
        clipPath.reset();
        if (mode == Mode.EDGE_TAB) {
            float er = dp(6f);
            if (prefs.edgeSide == AppPrefs.EDGE_LEFT) {
                edgeRadii[0] = 0f; edgeRadii[1] = 0f; edgeRadii[2] = er; edgeRadii[3] = er;
                edgeRadii[4] = er; edgeRadii[5] = er; edgeRadii[6] = 0f; edgeRadii[7] = 0f;
            } else {
                edgeRadii[0] = er; edgeRadii[1] = er; edgeRadii[2] = 0f; edgeRadii[3] = 0f;
                edgeRadii[4] = 0f; edgeRadii[5] = 0f; edgeRadii[6] = er; edgeRadii[7] = er;
            }
            clipPath.addRoundRect(outerRect, edgeRadii, Path.Direction.CW);
        } else {
            clipPath.addRoundRect(outerRect, corner, corner, Path.Direction.CW);
        }

        // 1–2b. Rebuild offscreen static shell background only when size/mode/theme/color/opacity change
        boolean bgDirty = (bgCacheBitmap == null || bgCacheBitmap.isRecycled()
                || iw != bgCacheW || ih != bgCacheH
                || mode != bgCacheMode || prefs.edgeSide != bgCacheEdgeSide
                || c1 != bgCacheC1 || c2 != bgCacheC2
                || Math.abs(op - bgCacheOp) >= 0.005f
                || tint != bgCacheTint || th.id != bgCacheThemeId);
        Canvas origCanvas = canvas;
        if (bgDirty) {
            if (bgCacheBitmap == null || bgCacheBitmap.isRecycled() || iw != bgCacheW || ih != bgCacheH) {
                if (bgCacheBitmap != null && !bgCacheBitmap.isRecycled()) {
                    bgCacheBitmap.recycle();
                }
                bgCacheBitmap = Bitmap.createBitmap(iw, ih, Bitmap.Config.ARGB_8888);
                bgCacheCanvas = new Canvas(bgCacheBitmap);
                bgCacheW = iw;
                bgCacheH = ih;
            } else {
                bgCacheBitmap.eraseColor(Color.TRANSPARENT);
            }
            bgCacheMode = mode;
            bgCacheEdgeSide = prefs.edgeSide;
            bgCacheC1 = c1;
            bgCacheC2 = c2;
            bgCacheOp = op;
            bgCacheTint = tint;
            bgCacheThemeId = th.id;

            canvas = bgCacheCanvas;
            int bgSave = canvas.save();
            canvas.clipPath(clipPath);

        // 1. Base crystal fill
        fillPaint.setShader(null);
        fillPaint.setStyle(Paint.Style.FILL);
        float baseAlpha = Math.max(th.baseAlphaMin, Math.min(th.baseAlphaMax, op * th.baseAlphaScale + th.baseAlphaBias));
        fillPaint.setColor(withAlpha(th.baseRgb, baseAlpha));
        canvas.drawRect(outerRect, fillPaint);

        // 2. Cached theme/cover refraction gradient + aurora
        if (cachedBgTint != null) {
            fillPaint.setShader(cachedBgTint);
            canvas.drawRect(outerRect, fillPaint);
        }
        if (cachedAurora1 != null) {
            fillPaint.setShader(cachedAurora1);
            canvas.drawRect(outerRect, fillPaint);
        }
        if (cachedAurora2 != null) {
            fillPaint.setShader(cachedAurora2);
            canvas.drawRect(outerRect, fillPaint);
        }
        fillPaint.setShader(null);

        // 2b. Theme-specific architectural decorations
        if (mode != Mode.EDGE_TAB) {
            if (th.bg == AppTheme.BgStyle.FROST_SLAB) {
                // Top architectural frost accent strip
                fillPaint.setColor(withAlpha(c1, 0.85f));
                tmpRect.set(dp(12f), dp(1.5f), w - dp(12f), dp(3.5f));
                canvas.drawRoundRect(tmpRect, dp(1f), dp(1f), fillPaint);
                // Geometric Arctic snowflake prism bottom-right
                float scx = w - dp(18f), scy = h - dp(15f), hexR = dp(4.8f);
                strokePaint.setShader(null);
                strokePaint.setColor(withAlpha(c1, 0.13f));
                strokePaint.setStrokeWidth(dp(0.8f));
                for (int i = 0; i < 6; i++) {
                    double a = i * (Math.PI / 3.0);
                    double a2 = (i + 1) * (Math.PI / 3.0);
                    canvas.drawLine(scx, scy, scx + (float) Math.cos(a) * dp(11f), scy + (float) Math.sin(a) * dp(11f), strokePaint);
                    float mx = scx + (float) Math.cos(a) * dp(6.2f), my = scy + (float) Math.sin(a) * dp(6.2f);
                    for (double off : new double[]{-0.55, 0.55}) {
                        double ba = a + off;
                        canvas.drawLine(mx, my, mx + (float) Math.cos(ba) * dp(3.2f), my + (float) Math.sin(ba) * dp(3.2f), strokePaint);
                    }
                    canvas.drawLine(
                            scx + (float) Math.cos(a) * hexR, scy + (float) Math.sin(a) * hexR,
                            scx + (float) Math.cos(a2) * hexR, scy + (float) Math.sin(a2) * hexR,
                            strokePaint
                    );
                }
                // Inner frost hairline frame + corner notch ticks
                float ins = dp(3.8f);
                tmpRect.set(ins, ins, w - ins, h - ins);
                strokePaint.setStrokeWidth(dp(0.75f));
                strokePaint.setColor(withAlpha(c1, 0.20f));
                canvas.drawRoundRect(tmpRect, Math.max(dp(1.5f), corner - dp(2.5f)), Math.max(dp(1.5f), corner - dp(2.5f)), strokePaint);
                strokePaint.setColor(withAlpha(c1, 0.45f));
                strokePaint.setStrokeWidth(dp(0.95f));
                float nt = dp(3f);
                canvas.drawLine(tmpRect.left, tmpRect.top, tmpRect.left + nt, tmpRect.top, strokePaint);
                canvas.drawLine(tmpRect.left, tmpRect.top, tmpRect.left, tmpRect.top + nt, strokePaint);
                canvas.drawLine(tmpRect.right, tmpRect.top, tmpRect.right - nt, tmpRect.top, strokePaint);
                canvas.drawLine(tmpRect.right, tmpRect.top, tmpRect.right, tmpRect.top + nt, strokePaint);
                canvas.drawLine(tmpRect.left, tmpRect.bottom, tmpRect.left + nt, tmpRect.bottom, strokePaint);
                canvas.drawLine(tmpRect.left, tmpRect.bottom, tmpRect.left, tmpRect.bottom - nt, strokePaint);
                canvas.drawLine(tmpRect.right, tmpRect.bottom, tmpRect.right - nt, tmpRect.bottom, strokePaint);
                canvas.drawLine(tmpRect.right, tmpRect.bottom, tmpRect.right, tmpRect.bottom - nt, strokePaint);
                if (mode == Mode.CARD || mode == Mode.SETTINGS) {
                    tmpRect.set(dp(52f), dp(10f), w - dp(58f), dp(47f));
                    fillPaint.setColor(rgba(46, 51, 64, 0.62f));
                    canvas.drawRoundRect(tmpRect, dp(4f), dp(4f), fillPaint);
                    strokePaint.setStrokeWidth(dp(0.75f));
                    strokePaint.setColor(withAlpha(c1, 0.26f));
                    canvas.drawRoundRect(tmpRect, dp(4f), dp(4f), strokePaint);
                    fillPaint.setColor(withAlpha(c1, 0.90f));
                    canvas.drawRect(tmpRect.left + dp(0.8f), tmpRect.top + dp(3f), tmpRect.left + dp(2.8f), tmpRect.bottom - dp(3f), fillPaint);

                    tmpRect.set(dp(6f), dp(74f), w - dp(6f), dp(108f));
                    fillPaint.setColor(rgba(41, 48, 61, 0.56f));
                    canvas.drawRoundRect(tmpRect, dp(5f), dp(5f), fillPaint);
                    strokePaint.setColor(withAlpha(c1, 0.24f));
                    canvas.drawRoundRect(tmpRect, dp(5f), dp(5f), strokePaint);
                }
            } else if (th.bg == AppTheme.BgStyle.VINYL_DECK) {
                // Ghosted vinyl grooves peeking from right edge
                float vcx = w + dp(6f), vcy = h * 0.55f;
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.85f));
                strokePaint.setColor(rgba(255, 255, 255, 0.055f));
                for (float vr : new float[]{22f, 31f, 40f, 49f}) {
                    canvas.drawCircle(vcx, vcy, dp(vr), strokePaint);
                }
                strokePaint.setStrokeWidth(dp(1.25f));
                strokePaint.setColor(withAlpha(c1, 0.14f));
                canvas.drawCircle(vcx, vcy, dp(13f), strokePaint);
                // Vertical Spotify Green active strip left edge
                float sh = Math.max(dp(8f), h * 0.40f);
                tmpRect.set(dp(1.2f), (h - sh) * 0.5f, dp(3.4f), (h + sh) * 0.5f);
                fillPaint.setColor(withAlpha(c1, 0.88f));
                canvas.drawRoundRect(tmpRect, dp(1.1f), dp(1.1f), fillPaint);
                if (mode == Mode.CARD || mode == Mode.SETTINGS) {
                    tmpRect.set(dp(52f), dp(10f), w - dp(58f), dp(47f));
                    fillPaint.setColor(rgba(20, 24, 21, 0.68f));
                    canvas.drawRoundRect(tmpRect, dp(6f), dp(6f), fillPaint);
                    strokePaint.setStrokeWidth(dp(0.8f));
                    strokePaint.setColor(withAlpha(c1, 0.24f));
                    canvas.drawRoundRect(tmpRect, dp(6f), dp(6f), strokePaint);
                    strokePaint.setColor(withAlpha(c1, 0.72f));
                    strokePaint.setStrokeWidth(dp(1.0f));
                    float wx = tmpRect.right - dp(12f), wy = tmpRect.top + dp(6f);
                    float[] wLens = new float[]{7.5f, 6f, 4.5f};
                    for (int i = 0; i < 3; i++) {
                        float yy = wy + i * dp(2.1f);
                        canvas.drawLine(wx, yy + dp(0.4f), wx + dp(wLens[i]), yy - dp(0.4f), strokePaint);
                    }

                    tmpRect.set(dp(6f), dp(74f), w - dp(6f), dp(108f));
                    fillPaint.setColor(rgba(13, 18, 15, 0.78f));
                    canvas.drawRoundRect(tmpRect, dp(8f), dp(8f), fillPaint);
                    strokePaint.setColor(rgba(30, 215, 96, 0.22f));
                    canvas.drawRoundRect(tmpRect, dp(8f), dp(8f), strokePaint);
                }
            } else if (th.bg == AppTheme.BgStyle.HORIZON) {
                // Iconic sliced retro synthwave sun on right side
                float scx = w * 0.80f, scy = h * 0.42f;
                float sr = Math.min(dp(18f), h * 0.38f);
                fillPaint.setShader(null);
                fillPaint.setColor(withAlpha(c2, 0.24f));
                canvas.drawCircle(scx, scy, sr, fillPaint);
                fillPaint.setColor(withAlpha(th.baseRgb, 0.78f));
                float[] slices = new float[]{1.1f, 1.5f, 2.0f, 2.5f};
                for (int i = 0; i < 4; i++) {
                    float sy = scy + sr * (0.14f + i * 0.21f);
                    canvas.drawRect(scx - sr - dp(1f), sy, scx + sr + dp(1f), sy + dp(slices[i]), fillPaint);
                }
                // Perspective neon horizon grid bottom strip
                float gridH = (mode == Mode.PILL) ? dp(8f) : dp(16f);
                float gy0 = Math.max(h * 0.5f, h - gridH);
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.85f));
                strokePaint.setColor(withAlpha(c1, 0.30f));
                canvas.drawLine(0f, gy0, w, gy0, strokePaint);
                strokePaint.setStrokeWidth(dp(0.65f));
                strokePaint.setColor(withAlpha(c1, 0.12f));
                canvas.drawLine(0f, gy0 + gridH * 0.38f, w, gy0 + gridH * 0.38f, strokePaint);
                canvas.drawLine(0f, gy0 + gridH * 0.72f, w, gy0 + gridH * 0.72f, strokePaint);
                for (int i = -3; i <= 3; i++) {
                    float topX = w * 0.5f + i * (w * 0.08f);
                    float botX = w * 0.5f + i * (w * 0.20f);
                    canvas.drawLine(topX, gy0, botX, h, strokePaint);
                }
                if (mode == Mode.CARD || mode == Mode.SETTINGS) {
                    tmpRect.set(dp(52f), dp(10f), w - dp(58f), dp(47f));
                    fillPaint.setColor(rgba(36, 18, 28, 0.56f));
                    canvas.drawRoundRect(tmpRect, dp(8f), dp(8f), fillPaint);
                    strokePaint.setStrokeWidth(dp(0.8f));
                    strokePaint.setColor(withAlpha(c1, 0.38f));
                    canvas.drawRoundRect(tmpRect, dp(8f), dp(8f), strokePaint);
                }
            } else if (th.bg == AppTheme.BgStyle.STEALTH) {
                // Pure OLED precision hairline frame + 4 corner registration crosshairs (+)
                float ins = dp(3.8f);
                tmpRect.set(ins, ins, w - ins, h - ins);
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.65f));
                strokePaint.setColor(rgba(255, 255, 255, 0.10f));
                canvas.drawRoundRect(tmpRect, Math.max(dp(1.5f), corner - dp(2.2f)), Math.max(dp(1.5f), corner - dp(2.2f)), strokePaint);
                strokePaint.setStrokeWidth(dp(0.75f));
                strokePaint.setColor(rgba(255, 255, 255, 0.36f));
                float cl = dp(2.4f);
                float[] xs = new float[]{tmpRect.left, tmpRect.right};
                float[] ys = new float[]{tmpRect.top, tmpRect.bottom};
                for (float px : xs) {
                    for (float py : ys) {
                        canvas.drawLine(px - cl, py, px + cl, py, strokePaint);
                        canvas.drawLine(px, py - cl, px, py + cl, strokePaint);
                    }
                }
                if (mode == Mode.CARD || mode == Mode.SETTINGS) {
                    strokePaint.setStrokeWidth(dp(0.7f));
                    strokePaint.setColor(rgba(255, 255, 255, 0.14f));
                    tmpRect.set(dp(52f), dp(10f), w - dp(58f), dp(47f));
                    canvas.drawRoundRect(tmpRect, dp(3f), dp(3f), strokePaint);
                    fillPaint.setShader(null);
                    fillPaint.setColor(rgba(255, 255, 255, 0.90f));
                    canvas.drawCircle(tmpRect.right - dp(5f), tmpRect.top + dp(5f), dp(1.2f), fillPaint);

                    strokePaint.setColor(rgba(255, 255, 255, 0.12f));
                    tmpRect.set(dp(6f), dp(74f), w - dp(6f), dp(108f));
                    canvas.drawRoundRect(tmpRect, dp(3f), dp(3f), strokePaint);
                }
            } else if (th.bg == AppTheme.BgStyle.BENTO) {
                // 3 Catppuccin pastel macOS window dots centered at top
                int[] dotCols = new int[]{
                        rgba(243, 139, 168, 0.90f),
                        rgba(250, 179, 135, 0.90f),
                        rgba(166, 227, 161, 0.90f)
                };
                float dcx = w * 0.5f, dcy = dp(4.5f);
                fillPaint.setShader(null);
                for (int i = 0; i < 3; i++) {
                    fillPaint.setColor(dotCols[i]);
                    canvas.drawCircle(dcx + (i - 1) * dp(5.5f), dcy, dp(1.7f), fillPaint);
                }
                if (mode == Mode.CARD || mode == Mode.SETTINGS) {
                    // Cozy inner Bento sub-card framing Row 1
                    tmpRect.set(dp(6f), dp(6f), w - dp(6f), dp(51f));
                    fillPaint.setColor(withAlpha(c1, 0.11f));
                    canvas.drawRoundRect(tmpRect, dp(12f), dp(12f), fillPaint);
                    strokePaint.setShader(null);
                    strokePaint.setStrokeWidth(dp(0.8f));
                    strokePaint.setColor(withAlpha(c1, 0.28f));
                    canvas.drawRoundRect(tmpRect, dp(12f), dp(12f), strokePaint);
                    // Matching cozy Row 3 Pastel Bento Dock
                    tmpRect.set(dp(6f), dp(74f), w - dp(6f), dp(108f));
                    fillPaint.setColor(withAlpha(c2, 0.10f));
                    canvas.drawRoundRect(tmpRect, dp(12f), dp(12f), fillPaint);
                    strokePaint.setColor(withAlpha(c2, 0.28f));
                    canvas.drawRoundRect(tmpRect, dp(12f), dp(12f), strokePaint);
                }
            } else if (th.bg == AppTheme.BgStyle.HYPER_OS && (mode == Mode.CARD || mode == Mode.SETTINGS)) {
                // HyperOS Control Center bottom pill-dock framing playback controls
                tmpRect.set(dp(6f), dp(74f), w - dp(6f), dp(108f));
                fillPaint.setColor(rgba(255, 255, 255, 0.07f));
                canvas.drawRoundRect(tmpRect, dp(15f), dp(15f), fillPaint);
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.8f));
                strokePaint.setColor(withAlpha(c1, 0.24f));
                canvas.drawRoundRect(tmpRect, dp(15f), dp(15f), strokePaint);
            } else if (th.bg == AppTheme.BgStyle.CYBER_HUD) {
                // Subtle horizontal scanlines
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.6f));
                strokePaint.setColor(rgba(166, 198, 255, 0.055f));
                float step = dp(3.5f);
                for (float sy = step; sy < h; sy += step) {
                    canvas.drawLine(0f, sy, w, sy, strokePaint);
                }
                // Top telemetry scale ticks
                strokePaint.setStrokeWidth(dp(0.8f));
                strokePaint.setColor(withAlpha(c1, 0.42f));
                for (float tx = dp(13f); tx < w - dp(12f); tx += dp(9f)) {
                    canvas.drawLine(tx, dp(1.5f), tx, dp(3.2f), strokePaint);
                }
                // Neon PCB circuit traces on right side
                strokePaint.setColor(withAlpha(c1, 0.18f));
                fillPaint.setShader(null);
                fillPaint.setColor(withAlpha(c1, 0.26f));
                canvas.drawLine(w - dp(32f), dp(9f), w - dp(16f), dp(9f), strokePaint);
                canvas.drawLine(w - dp(16f), dp(9f), w - dp(10f), dp(15f), strokePaint);
                canvas.drawLine(w - dp(10f), dp(15f), w - dp(10f), Math.max(dp(18f), h * 0.48f), strokePaint);
                canvas.drawCircle(w - dp(32f), dp(9f), dp(1.5f), fillPaint);
                strokePaint.setColor(withAlpha(c2, 0.16f));
                fillPaint.setColor(withAlpha(c2, 0.24f));
                canvas.drawLine(w - dp(38f), h - dp(9f), w - dp(19f), h - dp(9f), strokePaint);
                canvas.drawLine(w - dp(19f), h - dp(9f), w - dp(13f), h - dp(15f), strokePaint);
                canvas.drawCircle(w - dp(38f), h - dp(9f), dp(1.5f), fillPaint);
                if (mode == Mode.CARD || mode == Mode.SETTINGS) {
                    tmpRect.set(dp(52f), dp(10f), w - dp(58f), dp(47f));
                    fillPaint.setColor(rgba(10, 13, 28, 0.72f));
                    canvas.drawRoundRect(tmpRect, dp(2.5f), dp(2.5f), fillPaint);
                    strokePaint.setStrokeWidth(dp(0.85f));
                    strokePaint.setColor(withAlpha(c1, 0.52f));
                    canvas.drawRoundRect(tmpRect, dp(2.5f), dp(2.5f), strokePaint);
                    fillPaint.setColor(withAlpha(c2, 0.90f));
                    canvas.drawRect(tmpRect.right - dp(10f), tmpRect.top + dp(3f), tmpRect.right - dp(2.5f), tmpRect.top + dp(4.5f), fillPaint);

                    tmpRect.set(dp(6f), dp(74f), w - dp(6f), dp(108f));
                    fillPaint.setColor(rgba(10, 13, 26, 0.72f));
                    canvas.drawRoundRect(tmpRect, dp(2.5f), dp(2.5f), fillPaint);
                    strokePaint.setColor(withAlpha(c2, 0.38f));
                    canvas.drawRoundRect(tmpRect, dp(2.5f), dp(2.5f), strokePaint);
                    strokePaint.setColor(withAlpha(c1, 0.75f));
                    strokePaint.setStrokeWidth(dp(1.0f));
                    canvas.drawLine(tmpRect.left + dp(1.8f), tmpRect.top + dp(1.8f), tmpRect.left + dp(6.5f), tmpRect.top + dp(1.8f), strokePaint);
                    canvas.drawLine(tmpRect.right - dp(6.5f), tmpRect.bottom - dp(1.8f), tmpRect.right - dp(1.8f), tmpRect.bottom - dp(1.8f), strokePaint);
                }
            } else if (th.bg == AppTheme.BgStyle.VINTAGE_DECK) {
                // Subtle horizontal brushed-metal texture lines
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.6f));
                strokePaint.setColor(rgba(242, 204, 140, 0.045f));
                float step = dp(4.5f);
                for (float sy = step; sy < h; sy += step) {
                    canvas.drawLine(0f, sy, w, sy, strokePaint);
                }
                // Recessed warm-amber VFD display window behind title/artist in Card/Settings
                if (mode == Mode.CARD || mode == Mode.SETTINGS) {
                    tmpRect.set(dp(52f), dp(9f), w - dp(58f), dp(46f));
                    fillPaint.setShader(null);
                    fillPaint.setColor(rgba(16, 12, 8, 0.64f));
                    canvas.drawRoundRect(tmpRect, dp(3.5f), dp(3.5f), fillPaint);
                    strokePaint.setStrokeWidth(dp(0.8f));
                    strokePaint.setColor(withAlpha(c1, 0.40f));
                    canvas.drawRoundRect(tmpRect, dp(3.5f), dp(3.5f), strokePaint);
                }
                // 4 Brass corner screws/rivets
                float ins = dp(5.5f);
                float[][] pts = new float[][]{{ins, ins}, {w - ins, ins}, {ins, h - ins}, {w - ins, h - ins}};
                for (float[] p : pts) {
                    fillPaint.setColor(rgba(194, 148, 76, 0.68f));
                    canvas.drawCircle(p[0], p[1], dp(1.8f), fillPaint);
                    strokePaint.setStrokeWidth(dp(0.6f));
                    strokePaint.setColor(rgba(40, 26, 14, 0.85f));
                    canvas.drawCircle(p[0], p[1], dp(1.8f), strokePaint);
                    canvas.drawLine(p[0] - dp(1.1f), p[1] - dp(0.9f), p[0] + dp(1.1f), p[1] + dp(0.9f), strokePaint);
                }
            } else if (th.bg == AppTheme.BgStyle.AERO_GLASS) {
                // Classic Windows 7 diagonal translucent Aero light streaks
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(18f));
                strokePaint.setColor(rgba(255, 255, 255, 0.08f));
                canvas.drawLine(w * 0.15f, -dp(6f), w * 0.45f, h + dp(6f), strokePaint);
                strokePaint.setStrokeWidth(dp(10f));
                strokePaint.setColor(rgba(255, 255, 255, 0.055f));
                canvas.drawLine(w * 0.58f, -dp(6f), w * 0.82f, h + dp(6f), strokePaint);

                // Iconic upper-half glossy white Aero sheen
                float glossH = h * 0.46f;
                fillPaint.setShader(null);
                fillPaint.setColor(rgba(255, 255, 255, 0.14f));
                canvas.drawRect(0f, 0f, w, glossH, fillPaint);
                strokePaint.setStrokeWidth(dp(0.75f));
                strokePaint.setColor(rgba(255, 255, 255, 0.16f));
                canvas.drawLine(0f, glossH, w, glossH, strokePaint);
            } else if (th.bg == AppTheme.BgStyle.WHATSAPP) {
                // Faint WhatsApp chat-wallpaper staggered micro-dot pattern
                fillPaint.setShader(null);
                fillPaint.setColor(rgba(233, 237, 239, 0.045f));
                float step = dp(14f);
                int row = 0;
                for (float sy = dp(7f); sy < h; sy += step, row++) {
                    float off = (row % 2 == 1) ? step * 0.5f : 0f;
                    for (float sx = dp(7f) + off; sx < w; sx += step) {
                        canvas.drawCircle(sx, sy, dp(0.9f), fillPaint);
                    }
                }
                // Outgoing WhatsApp voice-note bubble framing Row 1 & Row 2 in Card/Settings
                if (mode == Mode.CARD || mode == Mode.SETTINGS) {
                    tmpRect.set(dp(6f), dp(6f), w - dp(6f), dp(73f));
                    fillPaint.setColor(rgba(0, 92, 75, 0.40f));
                    canvas.drawRoundRect(tmpRect, dp(10f), dp(10f), fillPaint);
                    strokePaint.setShader(null);
                    strokePaint.setStrokeWidth(dp(0.85f));
                    strokePaint.setColor(withAlpha(c1, 0.26f));
                    canvas.drawRoundRect(tmpRect, dp(10f), dp(10f), strokePaint);
                    // Signature WhatsApp blue double checkmarks (✓✓) left of total timestamp
                    strokePaint.setStrokeWidth(dp(1.05f));
                    strokePaint.setColor(withAlpha(c2, 0.95f));
                    float bx = w - dp(39f);
                    float by = dp(69.5f);
                    canvas.drawLine(bx, by, bx + dp(1.8f), by + dp(1.9f), strokePaint);
                    canvas.drawLine(bx + dp(1.8f), by + dp(1.9f), bx + dp(5.0f), by - dp(1.8f), strokePaint);
                    canvas.drawLine(bx + dp(3.0f), by, bx + dp(4.8f), by + dp(1.9f), strokePaint);
                    canvas.drawLine(bx + dp(4.8f), by + dp(1.9f), bx + dp(8.0f), by - dp(1.8f), strokePaint);
                }
            } else if (th.bg == AppTheme.BgStyle.YT_MUSIC) {
                // Iconic YouTube Music Red Play-Disc watermark right background
                float dcx = w - dp(21f), dcy = h * 0.56f;
                fillPaint.setShader(null);
                fillPaint.setColor(withAlpha(c1, 0.11f));
                canvas.drawCircle(dcx, dcy, dp(16f), fillPaint);
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.85f));
                strokePaint.setColor(rgba(255, 255, 255, 0.12f));
                canvas.drawCircle(dcx, dcy, dp(10.5f), strokePaint);
                iconPath.reset();
                iconPath.moveTo(dcx - dp(2.6f), dcy - dp(3.8f));
                iconPath.lineTo(dcx + dp(4.3f), dcy);
                iconPath.lineTo(dcx - dp(2.6f), dcy + dp(3.8f));
                iconPath.close();
                fillPaint.setColor(rgba(255, 255, 255, 0.16f));
                canvas.drawPath(iconPath, fillPaint);
                // Crisp 1.8dp YouTube Red top hairline bar
                fillPaint.setColor(withAlpha(c1, 0.88f));
                float barInset = dp(10f);
                if (w > barInset * 2f + dp(4f)) {
                    canvas.drawRect(barInset, dp(0.8f), w - barInset, dp(2.6f), fillPaint);
                }
                if (mode == Mode.CARD || mode == Mode.SETTINGS) {
                    tmpRect.set(dp(52f), dp(10f), w - dp(58f), dp(47f));
                    fillPaint.setColor(rgba(20, 20, 23, 0.68f));
                    canvas.drawRoundRect(tmpRect, dp(6f), dp(6f), fillPaint);
                    strokePaint.setStrokeWidth(dp(0.8f));
                    strokePaint.setColor(rgba(255, 255, 255, 0.12f));
                    canvas.drawRoundRect(tmpRect, dp(6f), dp(6f), strokePaint);
                    tmpRect.set(tmpRect.right - dp(11f), tmpRect.top + dp(3.6f), tmpRect.right - dp(3.6f), tmpRect.top + dp(5.5f));
                    fillPaint.setColor(withAlpha(c1, 0.90f));
                    canvas.drawRoundRect(tmpRect, dp(1f), dp(1f), fillPaint);

                    tmpRect.set(dp(6f), dp(74f), w - dp(6f), dp(108f));
                    fillPaint.setColor(rgba(26, 26, 28, 0.72f));
                    canvas.drawRoundRect(tmpRect, dp(8f), dp(8f), fillPaint);
                    strokePaint.setColor(rgba(255, 255, 255, 0.12f));
                    canvas.drawRoundRect(tmpRect, dp(8f), dp(8f), strokePaint);
                    fillPaint.setColor(withAlpha(c1, 0.42f));
                    canvas.drawRect(tmpRect.left + dp(9f), tmpRect.top, tmpRect.right - dp(9f), tmpRect.top + dp(1.1f), fillPaint);
                }
            } else if (th.bg == AppTheme.BgStyle.SILVER_FILIGREE) {
                // Animated counter-rotating gears rendered live in drawThemeAmbientFx()
                strokePaint.setShader(null);
                fillPaint.setShader(null);
                // Double baroque filigree border
                float ins = dp(3.5f);
                tmpRect.set(ins, ins, w - ins, h - ins);
                strokePaint.setStrokeWidth(dp(0.85f));
                strokePaint.setColor(rgba(219, 230, 245, 0.30f));
                canvas.drawRoundRect(tmpRect, Math.max(dp(2f), corner - dp(2.5f)), Math.max(dp(2f), corner - dp(2.5f)), strokePaint);
                if (h >= dp(68f)) {
                    float ins2 = dp(5.8f);
                    tmpRect.set(ins2, ins2, w - ins2, h - ins2);
                    strokePaint.setStrokeWidth(dp(0.65f));
                    strokePaint.setColor(withAlpha(c2, 0.24f));
                    canvas.drawRoundRect(tmpRect, Math.max(dp(1.5f), corner - dp(4f)), Math.max(dp(1.5f), corner - dp(4f)), strokePaint);
                }
                // Top center Victorian crest flourish
                float mcx = w * 0.5f;
                float mcy = dp(3.5f);
                strokePaint.setStrokeWidth(dp(0.85f));
                strokePaint.setColor(rgba(224, 235, 250, 0.48f));
                canvas.drawLine(mcx - dp(13f), mcy, mcx - dp(3.8f), mcy, strokePaint);
                canvas.drawLine(mcx + dp(3.8f), mcy, mcx + dp(13f), mcy, strokePaint);
                iconPath.reset();
                iconPath.moveTo(mcx, mcy - dp(2.0f));
                iconPath.lineTo(mcx + dp(2.6f), mcy);
                iconPath.lineTo(mcx, mcy + dp(2.0f));
                iconPath.lineTo(mcx - dp(2.6f), mcy);
                iconPath.close();
                fillPaint.setColor(withAlpha(c2, 0.86f));
                canvas.drawPath(iconPath, fillPaint);
                // Ornate 4-corner Victorian rosettes
                if (h >= dp(30f)) {
                    strokePaint.setColor(withAlpha(c2, 0.82f));
                    strokePaint.setStrokeWidth(dp(0.95f));
                    fillPaint.setColor(rgba(242, 247, 255, 0.90f));
                    float dr = dp(2.4f);
                    float[] xs = new float[]{ins + dp(1.8f), w - ins - dp(1.8f)};
                    float[] ys = new float[]{ins + dp(1.8f), h - ins - dp(1.8f)};
                    for (int xi = 0; xi < 2; xi++) {
                        for (int yi = 0; yi < 2; yi++) {
                            float dx = xs[xi];
                            float dy = ys[yi];
                            float sx = (xi == 0) ? 1f : -1f;
                            float sy = (yi == 0) ? 1f : -1f;
                            canvas.drawLine(dx, dy - dr, dx + dr, dy, strokePaint);
                            canvas.drawLine(dx + dr, dy, dx, dy + dr, strokePaint);
                            canvas.drawLine(dx, dy + dr, dx - dr, dy, strokePaint);
                            canvas.drawLine(dx - dr, dy, dx, dy - dr, strokePaint);
                            canvas.drawLine(dx + sx * dr, dy + sy * dr, dx + sx * (dr + dp(2.4f)), dy + sy * (dr + dp(2.4f)), strokePaint);
                            canvas.drawCircle(dx, dy, dp(0.8f), fillPaint);
                        }
                    }
                }
                // Case-file velvet nameplate plaque framing Row 1 in Card/Settings
                if (mode == Mode.CARD || mode == Mode.SETTINGS) {
                    tmpRect.set(dp(52f), dp(10f), w - dp(58f), dp(47f));
                    fillPaint.setColor(rgba(13, 18, 33, 0.62f));
                    canvas.drawRoundRect(tmpRect, dp(4.5f), dp(4.5f), fillPaint);
                    strokePaint.setStrokeWidth(dp(0.8f));
                    strokePaint.setColor(rgba(219, 230, 245, 0.36f));
                    canvas.drawRoundRect(tmpRect, dp(4.5f), dp(4.5f), strokePaint);
                    float pyMid = tmpRect.centerY();
                    fillPaint.setColor(withAlpha(c2, 0.85f));
                    for (float px : new float[]{tmpRect.left, tmpRect.right}) {
                        iconPath.reset();
                        iconPath.moveTo(px, pyMid - dp(1.8f));
                        iconPath.lineTo(px + dp(1.8f), pyMid);
                        iconPath.lineTo(px, pyMid + dp(1.8f));
                        iconPath.lineTo(px - dp(1.8f), pyMid);
                        iconPath.close();
                        canvas.drawPath(iconPath, fillPaint);
                    }
                }
            } else if (th.bg == AppTheme.BgStyle.ZZZ_STREET) {
                // Subtle CRT scanlines
                fillPaint.setShader(null);
                fillPaint.setColor(rgba(255, 255, 255, 0.028f));
                for (float sy = dp(3f); sy < h; sy += dp(3.2f)) {
                    canvas.drawRect(dp(1f), sy, w - dp(1f), sy + dp(0.75f), fillPaint);
                }
                // Bold top caution-tape banner
                fillPaint.setColor(rgba(8, 8, 10, 0.90f));
                canvas.drawRect(0f, 0f, w, dp(4.5f), fillPaint);
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(2.6f));
                strokePaint.setColor(withAlpha(c1, 0.82f));
                for (float tx = -dp(3f); tx < w + dp(5f); tx += dp(8f)) {
                    canvas.drawLine(tx + dp(3f), 0f, tx, dp(4.5f), strokePaint);
                }
                fillPaint.setColor(withAlpha(c2, 0.92f));
                canvas.drawRect(0f, dp(4.5f), w, dp(5.6f), fillPaint);
                // 4 industrial corner bolts
                float bIns = dp(5.5f);
                float[] bxs = new float[]{bIns, w - bIns};
                float[] bys = new float[]{dp(7.8f), h - bIns};
                for (float bx : bxs) {
                    for (float by : bys) {
                        fillPaint.setColor(rgba(46, 48, 54, 0.92f));
                        canvas.drawCircle(bx, by, dp(1.8f), fillPaint);
                        fillPaint.setColor(withAlpha(c1, 0.92f));
                        canvas.drawCircle(bx, by, dp(0.8f), fillPaint);
                    }
                }
                // Recessed CRT monitor screen framing Row 1 & street-punk bottom deck
                if (mode == Mode.CARD || mode == Mode.SETTINGS) {
                    tmpRect.set(dp(52f), dp(10f), w - dp(58f), dp(47f));
                    fillPaint.setColor(rgba(8, 8, 10, 0.80f));
                    canvas.drawRoundRect(tmpRect, dp(4f), dp(4f), fillPaint);
                    strokePaint.setStrokeWidth(dp(1.1f));
                    strokePaint.setColor(withAlpha(c1, 0.78f));
                    canvas.drawRoundRect(tmpRect, dp(4f), dp(4f), strokePaint);
                    fillPaint.setColor(withAlpha(c2, 0.96f));
                    canvas.drawCircle(tmpRect.right - dp(5f), tmpRect.top + dp(5f), dp(1.5f), fillPaint);

                    tmpRect.set(dp(6f), dp(74f), w - dp(6f), dp(108f));
                    fillPaint.setColor(rgba(23, 23, 26, 0.86f));
                    canvas.drawRoundRect(tmpRect, dp(6f), dp(6f), fillPaint);
                    strokePaint.setStrokeWidth(dp(1.15f));
                    strokePaint.setColor(withAlpha(c1, 0.68f));
                    canvas.drawRoundRect(tmpRect, dp(6f), dp(6f), strokePaint);
                    // 3 bold slanted orange chevron slashes (///) near bottom-right
                    strokePaint.setColor(withAlpha(c2, 0.86f));
                    strokePaint.setStrokeWidth(dp(1.8f));
                    for (int i = 0; i < 3; i++) {
                        float sx = tmpRect.right - dp(20f) + i * dp(5.5f);
                        canvas.drawLine(sx + dp(3f), tmpRect.bottom - dp(9f), sx, tmpRect.bottom - dp(2.2f), strokePaint);
                    }
                }
            } else if (th.bg == AppTheme.BgStyle.ASTRAL_EXPRESS) {
                // Sweeping celestial astrolabe orbit arcs
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.85f));
                strokePaint.setColor(withAlpha(c1, 0.18f));
                tmpRect.set(w * 0.34f, -h * 0.50f, w * 1.30f, h * 1.20f);
                canvas.drawOval(tmpRect, strokePaint);
                strokePaint.setColor(withAlpha(c2, 0.15f));
                tmpRect.set(w * 0.13f, h * 0.16f, w * 1.23f, h * 1.60f);
                canvas.drawOval(tmpRect, strokePaint);
                // Constellation network (animated orbital bead & twinkling starbursts live in drawThemeAmbientFx)
                float[][] nodes = new float[][]{
                        {w * 0.64f, Math.max(dp(6f), h * 0.22f)},
                        {w * 0.72f, Math.max(dp(5f), h * 0.14f)},
                        {w * 0.81f, Math.max(dp(8f), h * 0.26f)},
                        {w * 0.88f, Math.max(dp(6f), h * 0.18f)},
                        {w * 0.93f, Math.max(dp(10f), h * 0.34f)}
                };
                strokePaint.setStrokeWidth(dp(0.65f));
                strokePaint.setColor(withAlpha(c2, 0.18f));
                for (int i = 0; i < nodes.length - 1; i++) {
                    canvas.drawLine(nodes[i][0], nodes[i][1], nodes[i + 1][0], nodes[i + 1][1], strokePaint);
                }
                fillPaint.setColor(rgba(245, 250, 255, 0.55f));
                for (float[] n : nodes) {
                    canvas.drawCircle(n[0], n[1], dp(0.9f), fillPaint);
                }
                // Astral Express golden ticket rails with diamond end nodes
                if (w > dp(24f)) {
                    float rl = dp(12f), rr = w - dp(12f);
                    strokePaint.setStrokeWidth(dp(0.85f));
                    strokePaint.setColor(withAlpha(c1, 0.50f));
                    fillPaint.setColor(withAlpha(c1, 0.68f));
                    for (float ry : new float[]{dp(1.6f), h - dp(1.8f)}) {
                        canvas.drawLine(rl, ry, rr, ry, strokePaint);
                        for (float rx : new float[]{rl, rr}) {
                            iconPath.reset();
                            iconPath.moveTo(rx, ry - dp(1.5f));
                            iconPath.lineTo(rx + dp(1.5f), ry);
                            iconPath.lineTo(rx, ry + dp(1.5f));
                            iconPath.lineTo(rx - dp(1.5f), ry);
                            iconPath.close();
                            canvas.drawPath(iconPath, fillPaint);
                        }
                    }
                }
                // Golden boarding-pass ticket plaque + cabin console dock in Card/Settings
                if (mode == Mode.CARD || mode == Mode.SETTINGS) {
                    tmpRect.set(dp(52f), dp(10f), w - dp(58f), dp(47f));
                    fillPaint.setColor(rgba(10, 18, 41, 0.66f));
                    canvas.drawRoundRect(tmpRect, dp(4.5f), dp(4.5f), fillPaint);
                    strokePaint.setStrokeWidth(dp(0.85f));
                    strokePaint.setColor(withAlpha(c1, 0.46f));
                    canvas.drawRoundRect(tmpRect, dp(4.5f), dp(4.5f), strokePaint);
                    // Crimson livery edge bar
                    fillPaint.setColor(rgba(219, 59, 79, 0.92f));
                    canvas.drawRect(tmpRect.left + dp(0.8f), tmpRect.top + dp(3.8f), tmpRect.left + dp(2.6f), tmpRect.bottom - dp(3.8f), fillPaint);
                    // Boarding-pass ticket punch notches
                    float ny = tmpRect.centerY();
                    for (float nx : new float[]{tmpRect.left, tmpRect.right}) {
                        fillPaint.setColor(rgba(10, 15, 36, 0.92f));
                        canvas.drawCircle(nx, ny, dp(2.5f), fillPaint);
                        strokePaint.setColor(withAlpha(c1, 0.48f));
                        canvas.drawCircle(nx, ny, dp(2.5f), strokePaint);
                    }
                    strokePaint.setColor(withAlpha(c2, 0.60f));
                    float cl = dp(3.8f);
                    canvas.drawLine(tmpRect.left + dp(1.6f), tmpRect.top + dp(1.6f), tmpRect.left + dp(1.6f) + cl, tmpRect.top + dp(1.6f), strokePaint);
                    canvas.drawLine(tmpRect.left + dp(1.6f), tmpRect.top + dp(1.6f), tmpRect.left + dp(1.6f), tmpRect.top + dp(1.6f) + cl, strokePaint);
                    canvas.drawLine(tmpRect.right - dp(1.6f), tmpRect.bottom - dp(1.6f), tmpRect.right - dp(1.6f) - cl, tmpRect.bottom - dp(1.6f), strokePaint);
                    canvas.drawLine(tmpRect.right - dp(1.6f), tmpRect.bottom - dp(1.6f), tmpRect.right - dp(1.6f), tmpRect.bottom - dp(1.6f) - cl, strokePaint);
                    float sx = tmpRect.right - dp(6f), sy = tmpRect.top + dp(6f), sl = dp(2.7f);
                    strokePaint.setColor(withAlpha(c1, 0.90f));
                    canvas.drawLine(sx - sl, sy, sx + sl, sy, strokePaint);
                    canvas.drawLine(sx, sy - sl, sx, sy + sl, strokePaint);

                    // Starlight cabin console dock framing Row 3
                    tmpRect.set(dp(6f), dp(74f), w - dp(6f), dp(108f));
                    fillPaint.setColor(rgba(12, 20, 48, 0.68f));
                    canvas.drawRoundRect(tmpRect, dp(6f), dp(6f), fillPaint);
                    strokePaint.setColor(withAlpha(c1, 0.30f));
                    canvas.drawRoundRect(tmpRect, dp(6f), dp(6f), strokePaint);
                    strokePaint.setColor(withAlpha(c2, 0.42f));
                    canvas.drawLine(tmpRect.left + dp(8f), tmpRect.top + dp(0.7f), tmpRect.right - dp(8f), tmpRect.top + dp(0.7f), strokePaint);
                }
            } else if (th.bg == AppTheme.BgStyle.DISCORD_CLIENT) {
                // Authentic darker #1E1F22 left server rail + active-server pill indicator
                fillPaint.setShader(null);
                fillPaint.setColor(rgba(30, 31, 34, 0.85f));
                canvas.drawRect(0f, 0f, dp(5.5f), h, fillPaint);
                float indH = Math.max(dp(8f), Math.min(dp(24f), h * 0.50f));
                tmpRect.set(dp(1.2f), (h - indH) * 0.5f, dp(3.8f), (h + indH) * 0.5f);
                fillPaint.setColor(rgba(242, 245, 250, 0.92f));
                canvas.drawRoundRect(tmpRect, dp(1.3f), dp(1.3f), fillPaint);
                if (mode == Mode.CARD || mode == Mode.SETTINGS) {
                    tmpRect.set(dp(52f), dp(10f), w - dp(58f), dp(47f));
                    fillPaint.setColor(rgba(35, 36, 40, 0.84f));
                    canvas.drawRoundRect(tmpRect, dp(5f), dp(5f), fillPaint);
                    strokePaint.setShader(null);
                    strokePaint.setStrokeWidth(dp(0.75f));
                    strokePaint.setColor(rgba(255, 255, 255, 0.08f));
                    canvas.drawRoundRect(tmpRect, dp(5f), dp(5f), strokePaint);
                    fillPaint.setColor(withAlpha(c2, 0.96f));
                    tmpRect.set(tmpRect.left + dp(0.8f), tmpRect.top + dp(2.4f), tmpRect.left + dp(3.2f), tmpRect.bottom - dp(2.4f));
                    canvas.drawRoundRect(tmpRect, dp(1.2f), dp(1.2f), fillPaint);
                    for (int i = 0; i < 3; i++) {
                        canvas.drawCircle(w - dp(69.5f) + i * dp(3.5f), dp(15.5f), dp(1.1f), fillPaint);
                    }

                    tmpRect.set(dp(6f), dp(74f), w - dp(6f), dp(108f));
                    fillPaint.setColor(rgba(30, 31, 34, 0.84f));
                    canvas.drawRoundRect(tmpRect, dp(6f), dp(6f), fillPaint);
                    fillPaint.setColor(withAlpha(c2, 0.55f));
                    canvas.drawRect(tmpRect.left + dp(8f), tmpRect.top, tmpRect.left + dp(56f), tmpRect.top + dp(1.2f), fillPaint);
                }
            } else if (th.bg == AppTheme.BgStyle.MINECRAFT_GUI) {
                // Deepslate brick staggered texture below grass overhang
                fillPaint.setShader(null);
                strokePaint.setShader(null);
                float bw = dp(12f);
                float bh = dp(7.5f);
                int bHi = rgba(51, 51, 56, 0.30f);
                int bLo = rgba(28, 28, 33, 0.34f);
                strokePaint.setStrokeWidth(dp(0.8f));
                int row = 0;
                for (float py = dp(7.5f); py < h; py += bh, row++) {
                    float off = (row % 2 == 1) ? bw * 0.5f : 0f;
                    int col = 0;
                    for (float px = -off; px < w; px += bw, col++) {
                        float x0 = Math.max(0f, px);
                        float x1 = Math.min(w, px + bw - dp(0.8f));
                        float y1 = Math.min(h, py + bh - dp(0.8f));
                        if (x1 > x0 && y1 > py) {
                            fillPaint.setColor(((row + col) % 2 == 0) ? bHi : bLo);
                            canvas.drawRect(x0, py, x1, y1, fillPaint);
                        }
                    }
                    strokePaint.setColor(rgba(13, 13, 15, 0.42f));
                    canvas.drawLine(0f, py + bh - dp(0.4f), w, py + bh - dp(0.4f), strokePaint);
                }
                // Embedded subtle pixel ore flecks bottom-right
                if (h >= dp(32f) && w >= dp(90f)) {
                    float ps = dp(1.8f);
                    fillPaint.setColor(rgba(74, 237, 217, 0.55f));
                    float ox = w - dp(19f), oy = h - dp(13f);
                    canvas.drawRect(ox, oy, ox + ps, oy + ps, fillPaint);
                    canvas.drawRect(ox + dp(2.2f), oy + dp(1.1f), ox + dp(2.2f) + ps, oy + dp(1.1f) + ps, fillPaint);
                    canvas.drawRect(ox + dp(0.8f), oy + dp(2.5f), ox + dp(0.8f) + ps, oy + dp(2.5f) + ps, fillPaint);
                    fillPaint.setColor(rgba(23, 221, 98, 0.55f));
                    float ex = w - dp(32f), ey = h - dp(9f);
                    canvas.drawRect(ex, ey, ex + ps, ey + ps, fillPaint);
                    canvas.drawRect(ex + dp(2.2f), ey + dp(1.4f), ex + dp(2.2f) + ps, ey + dp(1.4f) + ps, fillPaint);
                }
                // Stepped pixel-art Grass Block overhang along top edge (max depth <= 7.5dp)
                fillPaint.setColor(rgba(94, 157, 52, 0.96f));
                canvas.drawRect(0f, 0f, w, dp(3.2f), fillPaint);
                fillPaint.setColor(rgba(121, 192, 90, 0.92f));
                canvas.drawRect(0f, 0f, w, dp(1.1f), fillPaint);
                final float[] overhang = new float[]{1.8f, 3.6f, 1.5f, 2.8f, 4.2f, 1.8f, 3.2f, 1.1f, 3.9f, 2.2f};
                float colW = dp(4.5f);
                int gi = 0;
                for (float cxG = 0f; cxG < w; cxG += colW, gi++) {
                    float cw = Math.min(colW, w - cxG);
                    float drop = dp(overhang[gi % overhang.length]);
                    fillPaint.setColor((gi % 2 == 0) ? rgba(94, 157, 52, 0.96f) : rgba(70, 122, 37, 0.95f));
                    canvas.drawRect(cxG, dp(3.2f), cxG + cw, dp(3.2f) + drop, fillPaint);
                    fillPaint.setColor(rgba(61, 43, 28, 0.85f));
                    canvas.drawRect(cxG, dp(3.2f) + drop, cxG + cw, dp(4.6f) + drop, fillPaint);
                }
                // Authentic 3D Minecraft bevel frame
                strokePaint.setStrokeWidth(dp(1.25f));
                strokePaint.setColor(rgba(194, 194, 199, 0.44f));
                canvas.drawLine(dp(1.2f), dp(7.6f), dp(1.2f), h - dp(1.2f), strokePaint);
                strokePaint.setColor(rgba(0, 0, 0, 0.62f));
                canvas.drawLine(dp(1.2f), h - dp(1.4f), w - dp(1.2f), h - dp(1.4f), strokePaint);
                canvas.drawLine(w - dp(1.4f), dp(7.6f), w - dp(1.4f), h - dp(1.2f), strokePaint);
                strokePaint.setStrokeWidth(dp(1.1f));
                strokePaint.setColor(rgba(0, 0, 0, 0.88f));
                canvas.drawRect(dp(0.55f), dp(0.55f), w - dp(0.55f), h - dp(0.55f), strokePaint);
                // Card/Settings: Jukebox dark-oak nameplate & Hotbar dock
                if (mode == Mode.CARD || mode == Mode.SETTINGS) {
                    tmpRect.set(dp(52f), dp(10f), w - dp(58f), dp(47f));
                    fillPaint.setColor(rgba(23, 20, 18, 0.78f));
                    canvas.drawRect(tmpRect, fillPaint);
                    strokePaint.setStrokeWidth(dp(1.05f));
                    strokePaint.setColor(rgba(24, 24, 24, 0.90f));
                    canvas.drawLine(tmpRect.left, tmpRect.top, tmpRect.right, tmpRect.top, strokePaint);
                    canvas.drawLine(tmpRect.left, tmpRect.top, tmpRect.left, tmpRect.bottom, strokePaint);
                    strokePaint.setColor(rgba(140, 140, 140, 0.78f));
                    canvas.drawLine(tmpRect.left, tmpRect.bottom, tmpRect.right, tmpRect.bottom, strokePaint);
                    canvas.drawLine(tmpRect.right, tmpRect.top, tmpRect.right, tmpRect.bottom, strokePaint);
                    // Tiny pixel Note Block eighth-note
                    float nx = tmpRect.right - dp(7.5f), ny = tmpRect.top + dp(4.5f), p = dp(1.4f);
                    fillPaint.setColor(withAlpha(c1, 0.92f));
                    canvas.drawRect(nx + p, ny, nx + 2 * p, ny + 3 * p, fillPaint);
                    canvas.drawRect(nx, ny + 2 * p, nx + p, ny + 3 * p, fillPaint);
                    fillPaint.setColor(withAlpha(c2, 0.92f));
                    canvas.drawRect(nx + 2 * p, ny, nx + 3 * p, ny + p, fillPaint);
                    canvas.drawRect(nx, ny + 3 * p, nx + p, ny + 4 * p, fillPaint);

                    tmpRect.set(dp(6f), dp(74f), w - dp(6f), dp(108f));
                    fillPaint.setColor(rgba(36, 36, 41, 0.86f));
                    canvas.drawRect(tmpRect, fillPaint);
                    strokePaint.setColor(rgba(24, 24, 24, 0.90f));
                    canvas.drawLine(tmpRect.left, tmpRect.top, tmpRect.right, tmpRect.top, strokePaint);
                    canvas.drawLine(tmpRect.left, tmpRect.top, tmpRect.left, tmpRect.bottom, strokePaint);
                    strokePaint.setColor(rgba(140, 140, 140, 0.78f));
                    canvas.drawLine(tmpRect.left, tmpRect.bottom, tmpRect.right, tmpRect.bottom, strokePaint);
                    canvas.drawLine(tmpRect.right, tmpRect.top, tmpRect.right, tmpRect.bottom, strokePaint);
                    strokePaint.setColor(rgba(0, 0, 0, 0.90f));
                    canvas.drawRect(tmpRect, strokePaint);
                }
            } else if (th.bg == AppTheme.BgStyle.TACTICAL_HUD) {
                // Faint cross-grid
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.75f));
                strokePaint.setColor(rgba(166, 184, 168, 0.04f));
                for (float px = dp(18f); px < w; px += dp(18f)) {
                    canvas.drawLine(px, dp(1f), px, h - dp(1f), strokePaint);
                }
                for (float py = dp(18f); py < h; py += dp(18f)) {
                    canvas.drawLine(dp(1f), py, w - dp(1f), py, strokePaint);
                }
                // Top tactical compass bearing strip + glowing amber heading caret
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.75f));
                strokePaint.setColor(rgba(217, 230, 217, 0.34f));
                int cIdx = 0;
                for (float cxT = dp(13f); cxT < w - dp(13f); cxT += dp(7f), cIdx++) {
                    float tickH = (cIdx % 3 == 0) ? dp(2.8f) : dp(1.6f);
                    canvas.drawLine(cxT, dp(1.6f), cxT, dp(1.6f) + tickH, strokePaint);
                }
                iconPath.reset();
                iconPath.moveTo(w * 0.5f - dp(2.4f), dp(1.6f));
                iconPath.lineTo(w * 0.5f + dp(2.4f), dp(1.6f));
                iconPath.lineTo(w * 0.5f, dp(4.8f));
                iconPath.close();
                fillPaint.setShader(null);
                fillPaint.setColor(withAlpha(c1, 0.92f));
                canvas.drawPath(iconPath, fillPaint);
                // Circular UAV radar sweep rings bottom-right
                float rcx = w - dp(21f), rcy = h - dp(17f);
                strokePaint.setColor(withAlpha(c2, 0.14f));
                canvas.drawCircle(rcx, rcy, dp(7.5f), strokePaint);
                canvas.drawCircle(rcx, rcy, dp(14f), strokePaint);
                canvas.drawLine(rcx - dp(15f), rcy, rcx + dp(15f), rcy, strokePaint);
                canvas.drawLine(rcx, rcy - dp(15f), rcx, rcy + dp(15f), strokePaint);
                fillPaint.setColor(rgba(255, 61, 51, 0.72f));
                canvas.drawCircle(rcx + dp(6.8f), rcy - dp(4.5f), dp(1.35f), fillPaint);
                iconPath.reset();
                iconPath.moveTo(rcx, rcy - dp(2f));
                iconPath.lineTo(rcx + dp(1.8f), rcy + dp(1.6f));
                iconPath.lineTo(rcx - dp(1.8f), rcy + dp(1.6f));
                iconPath.close();
                fillPaint.setColor(withAlpha(c2, 0.72f));
                canvas.drawPath(iconPath, fillPaint);
                // Top-right UAV green status dot
                fillPaint.setColor(rgba(57, 211, 83, 0.94f));
                canvas.drawCircle(w - dp(6.5f), dp(6.5f), dp(1.7f), fillPaint);
                // Amber corner L-brackets
                strokePaint.setStrokeWidth(dp(1.2f));
                strokePaint.setColor(withAlpha(c1, 0.86f));
                float bl = dp(7.5f);
                float m = dp(1.5f);
                canvas.drawLine(m, m, m + bl, m, strokePaint);
                canvas.drawLine(m, m, m, m + bl, strokePaint);
                canvas.drawLine(w - m, m, w - m - bl, m, strokePaint);
                canvas.drawLine(w - m, m, w - m, m + bl, strokePaint);
                canvas.drawLine(m, h - m, m + bl, h - m, strokePaint);
                canvas.drawLine(m, h - m, m, h - m - bl, strokePaint);
                canvas.drawLine(w - m, h - m, w - m - bl, h - m, strokePaint);
                canvas.drawLine(w - m, h - m, w - m, h - m - bl, strokePaint);
                if (mode == Mode.CARD || mode == Mode.SETTINGS) {
                    tmpRect.set(dp(52f), dp(10f), w - dp(58f), dp(47f));
                    fillPaint.setColor(rgba(15, 20, 18, 0.72f));
                    canvas.drawRoundRect(tmpRect, dp(2.5f), dp(2.5f), fillPaint);
                    strokePaint.setStrokeWidth(dp(0.8f));
                    strokePaint.setColor(withAlpha(c1, 0.34f));
                    canvas.drawRoundRect(tmpRect, dp(2.5f), dp(2.5f), strokePaint);
                    fillPaint.setColor(withAlpha(c1, 0.90f));
                    canvas.drawRect(tmpRect.left + dp(0.8f), tmpRect.top + dp(2.4f), tmpRect.left + dp(2.8f), tmpRect.bottom - dp(2.4f), fillPaint);
                    fillPaint.setColor(rgba(255, 61, 51, 0.85f));
                    canvas.drawCircle(tmpRect.right - dp(9f), tmpRect.top + dp(5f), dp(1.25f), fillPaint);
                    fillPaint.setColor(withAlpha(c2, 0.92f));
                    canvas.drawCircle(tmpRect.right - dp(4.8f), tmpRect.top + dp(5f), dp(1.25f), fillPaint);

                    tmpRect.set(dp(6f), dp(74f), w - dp(6f), dp(108f));
                    fillPaint.setColor(rgba(28, 33, 30, 0.82f));
                    canvas.drawRoundRect(tmpRect, dp(2.5f), dp(2.5f), fillPaint);
                    strokePaint.setColor(rgba(140, 153, 143, 0.28f));
                    canvas.drawRoundRect(tmpRect, dp(2.5f), dp(2.5f), strokePaint);
                }
            } else if (th.bg == AppTheme.BgStyle.LIFE_HUD) {
                // 6-facet floating green crystal diamond watermark on right background
                fillPaint.setShader(null);
                float dcx = w - dp(21f), dcy = h * 0.52f;
                float dh = Math.max(dp(8f), Math.min(dp(19f), h * 0.30f));
                float dw = dh * 0.54f;
                float ml = dcx - dw * 0.36f, mr = dcx + dw * 0.36f;
                drawTri(canvas, dcx, dcy - dh, dcx - dw, dcy, ml, dcy, rgba(117, 245, 107, 0.26f));
                drawTri(canvas, dcx, dcy - dh, ml, dcy, mr, dcy, rgba(61, 224, 87, 0.28f));
                drawTri(canvas, dcx, dcy - dh, mr, dcy, dcx + dw, dcy, rgba(20, 158, 56, 0.24f));
                drawTri(canvas, dcx, dcy + dh, ml, dcy, dcx - dw, dcy, rgba(46, 199, 71, 0.24f));
                drawTri(canvas, dcx, dcy + dh, mr, dcy, ml, dcy, rgba(23, 163, 56, 0.28f));
                drawTri(canvas, dcx, dcy + dh, dcx + dw, dcy, mr, dcy, rgba(13, 117, 41, 0.24f));
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.8f));
                strokePaint.setColor(rgba(255, 255, 255, 0.42f));
                canvas.drawLine(dcx, dcy - dh, ml, dcy, strokePaint);
                if (mode == Mode.CARD || mode == Mode.SETTINGS) {
                    tmpRect.set(dp(52f), dp(10f), w - dp(58f), dp(47f));
                    fillPaint.setColor(rgba(255, 255, 255, 0.66f));
                    canvas.drawRoundRect(tmpRect, dp(8f), dp(8f), fillPaint);
                    strokePaint.setStrokeWidth(dp(0.85f));
                    strokePaint.setColor(withAlpha(c2, 0.34f));
                    canvas.drawRoundRect(tmpRect, dp(8f), dp(8f), strokePaint);
                    float bx = tmpRect.right - dp(7f), by = tmpRect.top + dp(7f);
                    drawTri(canvas, bx, by - dp(3.8f), bx - dp(2.3f), by, bx, by + dp(3.8f), rgba(82, 240, 92, 0.95f));
                    drawTri(canvas, bx, by - dp(3.8f), bx, by + dp(3.8f), bx + dp(2.3f), by, rgba(20, 163, 51, 0.95f));

                    tmpRect.set(dp(6f), dp(74f), w - dp(6f), dp(108f));
                    fillPaint.setColor(rgba(255, 255, 255, 0.72f));
                    canvas.drawRoundRect(tmpRect, dp(9f), dp(9f), fillPaint);
                    strokePaint.setColor(withAlpha(c2, 0.30f));
                    canvas.drawRoundRect(tmpRect, dp(9f), dp(9f), strokePaint);
                }
            } else if (th.bg == AppTheme.BgStyle.MYTHIC_CREST) {
                // Inner ornate gold filigree frame + 4 corner diamond pips
                float ins = dp(3.2f);
                tmpRect.set(ins, ins, w - ins, h - ins);
                float fr = Math.max(dp(1.5f), corner - dp(2.2f));
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.8f));
                strokePaint.setColor(withAlpha(c1, 0.32f));
                canvas.drawRoundRect(tmpRect, fr, fr, strokePaint);
                float cd = dp(1.8f);
                int goldPip = withAlpha(c1, 0.74f);
                float[][] cPts = new float[][]{
                        {tmpRect.left + dp(0.6f), tmpRect.top + dp(0.6f)},
                        {tmpRect.right - dp(0.6f), tmpRect.top + dp(0.6f)},
                        {tmpRect.left + dp(0.6f), tmpRect.bottom - dp(0.6f)},
                        {tmpRect.right - dp(0.6f), tmpRect.bottom - dp(0.6f)}
                };
                for (float[] p : cPts) {
                    drawTri(canvas, p[0], p[1] - cd, p[0] - cd, p[1], p[0], p[1] + cd, goldPip);
                    drawTri(canvas, p[0], p[1] - cd, p[0], p[1] + cd, p[0] + cd, p[1], goldPip);
                }
                // Top-center MLBB 5v5 Match Scoreboard + Mythical Glory Winged Crest
                float mcx = w * 0.5f;
                fillPaint.setShader(null);
                fillPaint.setColor(rgba(47, 155, 255, 0.82f));
                tmpRect.set(mcx - dp(21.5f), dp(1.8f), mcx - dp(9.5f), dp(3.8f));
                canvas.drawRoundRect(tmpRect, dp(1f), dp(1f), fillPaint);
                fillPaint.setColor(rgba(255, 59, 92, 0.82f));
                tmpRect.set(mcx + dp(9.5f), dp(1.8f), mcx + dp(21.5f), dp(3.8f));
                canvas.drawRoundRect(tmpRect, dp(1f), dp(1f), fillPaint);
                drawTri(canvas, mcx - dp(9f), dp(1.6f), mcx - dp(2.6f), dp(4.5f), mcx - dp(3.8f), dp(2.2f), withAlpha(c1, 0.92f));
                drawTri(canvas, mcx + dp(9f), dp(1.6f), mcx + dp(3.8f), dp(2.2f), mcx + dp(2.6f), dp(4.5f), withAlpha(c1, 0.92f));
                int jewelCol = withAlpha(c2, 0.98f);
                drawTri(canvas, mcx, dp(1.3f), mcx - dp(2.1f), dp(3.7f), mcx, dp(6.1f), jewelCol);
                drawTri(canvas, mcx, dp(1.3f), mcx, dp(6.1f), mcx + dp(2.1f), dp(3.7f), jewelCol);
                // Right-side UPRIGHT square MLBB Land of Dawn minimap watermark
                float ms = Math.max(dp(14f), Math.min(dp(32f), h * 0.52f));
                float mx = w - ms - dp(8.5f);
                float my = (h - ms) * 0.52f;
                tmpRect.set(mx, my, mx + ms, my + ms);
                fillPaint.setColor(rgba(13, 13, 28, 0.52f));
                canvas.drawRoundRect(tmpRect, dp(3f), dp(3f), fillPaint);
                strokePaint.setStrokeWidth(dp(0.75f));
                strokePaint.setColor(withAlpha(c1, 0.34f));
                canvas.drawRoundRect(tmpRect, dp(3f), dp(3f), strokePaint);
                float pad = dp(2.5f);
                strokePaint.setColor(withAlpha(c1, 0.24f));
                canvas.drawLine(mx + pad, my + ms - pad, mx + pad, my + pad, strokePaint);
                canvas.drawLine(mx + pad, my + pad, mx + ms - pad, my + pad, strokePaint);
                canvas.drawLine(mx + pad, my + ms - pad, mx + ms - pad, my + ms - pad, strokePaint);
                canvas.drawLine(mx + ms - pad, my + ms - pad, mx + ms - pad, my + pad, strokePaint);
                canvas.drawLine(mx + pad, my + ms - pad, mx + ms - pad, my + pad, strokePaint);
                strokePaint.setStrokeWidth(dp(1.25f));
                strokePaint.setColor(rgba(61, 184, 245, 0.26f));
                canvas.drawLine(mx + pad, my + pad, mx + ms - pad, my + ms - pad, strokePaint);
                // Lord Pit (violet) & Turtle Pit (emerald)
                float pd = Math.max(dp(1.5f), ms * 0.068f);
                float lpx = mx + ms * 0.32f, lpy = my + ms * 0.32f;
                drawTri(canvas, lpx, lpy - pd, lpx - pd, lpy, lpx, lpy + pd, rgba(156, 61, 255, 0.85f));
                drawTri(canvas, lpx, lpy - pd, lpx, lpy + pd, lpx + pd, lpy, rgba(156, 61, 255, 0.85f));
                float tpx = mx + ms * 0.68f, tpy = my + ms * 0.68f;
                drawTri(canvas, tpx, tpy - pd, tpx - pd, tpy, tpx, tpy + pd, rgba(16, 194, 133, 0.85f));
                drawTri(canvas, tpx, tpy - pd, tpx, tpy + pd, tpx + pd, tpy, rgba(16, 194, 133, 0.85f));
                // Buff dots
                fillPaint.setColor(rgba(163, 82, 255, 0.78f));
                canvas.drawCircle(mx + ms * 0.30f, my + ms * 0.60f, dp(0.9f), fillPaint);
                fillPaint.setColor(rgba(255, 120, 41, 0.78f));
                canvas.drawCircle(mx + ms * 0.60f, my + ms * 0.78f, dp(0.9f), fillPaint);
                // Blue Base + 3 turrets (bottom-left)
                int blueCol = rgba(46, 168, 255, 0.86f);
                fillPaint.setColor(blueCol);
                canvas.drawCircle(mx + pad + dp(0.7f), my + ms - pad - dp(0.7f), dp(1.5f), fillPaint);
                canvas.drawCircle(mx + ms * 0.14f, my + ms * 0.58f, dp(0.8f), fillPaint);
                canvas.drawCircle(mx + ms * 0.36f, my + ms * 0.64f, dp(0.8f), fillPaint);
                canvas.drawCircle(mx + ms * 0.44f, my + ms * 0.86f, dp(0.8f), fillPaint);
                // Red Base + 3 turrets (top-right)
                int redCol = rgba(255, 59, 92, 0.86f);
                fillPaint.setColor(redCol);
                canvas.drawCircle(mx + ms - pad - dp(0.7f), my + pad + dp(0.7f), dp(1.5f), fillPaint);
                canvas.drawCircle(mx + ms * 0.56f, my + ms * 0.14f, dp(0.8f), fillPaint);
                canvas.drawCircle(mx + ms * 0.64f, my + ms * 0.36f, dp(0.8f), fillPaint);
                canvas.drawCircle(mx + ms * 0.86f, my + ms * 0.42f, dp(0.8f), fillPaint);
                // Gold Lane coin pip
                fillPaint.setColor(withAlpha(c1, 0.96f));
                canvas.drawCircle(mx + ms - pad - dp(0.4f), my + ms - pad - dp(0.4f), dp(1.25f), fillPaint);
                if (mode == Mode.CARD || mode == Mode.SETTINGS) {
                    // Hero Info plaque + 5 golden MLBB Rank Stars
                    tmpRect.set(dp(52f), dp(10f), w - dp(58f), dp(47f));
                    fillPaint.setColor(rgba(20, 15, 41, 0.78f));
                    canvas.drawRoundRect(tmpRect, dp(4.5f), dp(4.5f), fillPaint);
                    strokePaint.setStrokeWidth(dp(0.85f));
                    strokePaint.setColor(withAlpha(c1, 0.48f));
                    canvas.drawRoundRect(tmpRect, dp(4.5f), dp(4.5f), strokePaint);
                    fillPaint.setColor(withAlpha(c1, 0.92f));
                    canvas.drawRect(tmpRect.left + dp(0.8f), tmpRect.top + dp(4f), tmpRect.left + dp(2.4f), tmpRect.bottom * 0.5f + tmpRect.top * 0.5f, fillPaint);
                    fillPaint.setColor(withAlpha(c2, 0.92f));
                    canvas.drawRect(tmpRect.left + dp(0.8f), tmpRect.bottom * 0.5f + tmpRect.top * 0.5f, tmpRect.left + dp(2.4f), tmpRect.bottom - dp(4f), fillPaint);
                    int starCol = withAlpha(c1, 0.96f);
                    float[] sOffs = new float[]{dp(23f), dp(18f), dp(13f), dp(8f), dp(3.5f)};
                    float[] sRads = new float[]{dp(1.5f), dp(1.5f), dp(2.0f), dp(1.5f), dp(1.5f)};
                    for (int si = 0; si < 5; si++) {
                        float sx = tmpRect.right - sOffs[si];
                        float sy = tmpRect.top + dp(6.2f);
                        float sr = sRads[si];
                        drawTri(canvas, sx, sy - sr, sx - sr * 0.72f, sy, sx, sy + sr, starCol);
                        drawTri(canvas, sx, sy - sr, sx, sy + sr, sx + sr * 0.72f, sy, starCol);
                    }
                    // Armored Skill Bar dock + Right-Thumb Curved Skill-Wheel watermark
                    tmpRect.set(dp(6f), dp(74f), w - dp(6f), dp(108f));
                    fillPaint.setColor(rgba(15, 13, 36, 0.82f));
                    canvas.drawRoundRect(tmpRect, dp(5.5f), dp(5.5f), fillPaint);
                    strokePaint.setColor(withAlpha(c1, 0.40f));
                    canvas.drawRoundRect(tmpRect, dp(5.5f), dp(5.5f), strokePaint);
                    strokePaint.setColor(withAlpha(c1, 0.62f));
                    canvas.drawLine(tmpRect.left + dp(6f), tmpRect.top + dp(0.6f), tmpRect.right - dp(6f), tmpRect.top + dp(0.6f), strokePaint);
                    strokePaint.setColor(withAlpha(c2, 0.46f));
                    canvas.drawLine(tmpRect.left + dp(10f), tmpRect.bottom - dp(0.6f), tmpRect.right - dp(10f), tmpRect.bottom - dp(0.6f), strokePaint);
                    float wx = tmpRect.right - dp(6.8f), wy = tmpRect.bottom - dp(6.0f);
                    strokePaint.setStrokeWidth(dp(0.8f));
                    strokePaint.setColor(withAlpha(c1, 0.28f));
                    canvas.drawCircle(wx, wy, dp(3.0f), strokePaint);
                    fillPaint.setColor(rgba(56, 217, 255, 0.34f));
                    canvas.drawCircle(wx - dp(6.2f), wy + dp(0.4f), dp(1.3f), fillPaint);
                    fillPaint.setColor(rgba(46, 232, 108, 0.34f));
                    canvas.drawCircle(wx - dp(4.7f), wy - dp(4.5f), dp(1.3f), fillPaint);
                    fillPaint.setColor(withAlpha(c2, 0.38f));
                    canvas.drawCircle(wx - dp(0.4f), wy - dp(6.3f), dp(1.3f), fillPaint);
                }
            }
        }
            canvas.restoreToCount(bgSave);
            fillPaint.setShader(null);
            strokePaint.setShader(null);
            fillPaint.setAlpha(255);
            strokePaint.setAlpha(255);
            canvas = origCanvas;
        }

        if (bgCacheBitmap != null && !bgCacheBitmap.isRecycled()) {
            canvas.drawBitmap(bgCacheBitmap, 0f, 0f, null);
        }

        int save = canvas.save();
        canvas.clipPath(clipPath);

        float animT = media.playing ? ((SystemClock.elapsedRealtime() - animStartMs) * 0.001f) : 0f;
        ensureUnitShaders(c1, c2);
        if (mode != Mode.EDGE_TAB) {
            drawDynamicOptics(canvas, w, h, th, c1, c2, animT);
            drawThemeAmbientFx(canvas, w, h, th, c1, c2, animT);
        }

        // 3. Draw mode content
        marqueeNeeded = false;
        marqueeScrollingNow = false;
        if (mode == Mode.EDGE_TAB) {
            drawEdgeTab(canvas, w, h, th);
        } else if (mode == Mode.PILL) {
            drawPill(canvas, w, h, th);
        } else if (expandAlpha < 0.99f || !expandSpring.isSettled(1f)) {
            float ev = Math.max(0.25f, Math.min(1f, expandSpring.val));
            float sx = Math.min(1f, 0.94f + 0.06f * ev + 0.02f * Math.max(0f, expandSpring.val - 1f));
            float sy = Math.min(1f, 0.91f + 0.09f * Math.max(0f, ev));
            int contentSave = canvas.saveLayerAlpha(0f, 0f, w, h, Math.round(expandAlpha * 255f));
            canvas.scale(sx, sy, w * 0.5f, h * 0.15f);
            drawCard(canvas, w, th);
            if (mode == Mode.SETTINGS) {
                drawSettings(canvas, w, h, th);
            }
            canvas.restoreToCount(contentSave);
        } else {
            drawCard(canvas, w, th);
            if (mode == Mode.SETTINGS) {
                drawSettings(canvas, w, h, th);
            }
        }

        // 3b. Interactive glass tap ripples & live scrub preview bubble
        drawRipples(canvas);
        if (activeSlider != HIT_NONE && mode != Mode.EDGE_TAB) {
            drawScrubPreview(canvas, w, h, th);
        }

        // 4. Floating toast inside card/pill
        if (toastText != null && mode != Mode.EDGE_TAB) {
            drawToast(canvas, w, h, th);
        }

        canvas.restoreToCount(save);

        // 5. Inner optical bevel + cached Dual-Corner Specular Fresnel Rim
        strokePaint.setShader(null);
        strokePaint.setStrokeWidth(dp(0.75f));
        strokePaint.setColor(th.rimBevel);
        canvas.drawPath(clipPath, strokePaint);

        strokePaint.setStrokeWidth(dp(th.bg == AppTheme.BgStyle.STEALTH ? 0.9f : (1.25f + themePulseT * 0.35f)));
        strokePaint.setShader(cachedRim);
        canvas.drawPath(clipPath, strokePaint);

        // 5b. Cyberpunk HUD Corner L-Brackets (Tokyo theme)
        if (th.bg == AppTheme.BgStyle.CYBER_HUD && mode != Mode.EDGE_TAB) {
            float arm = dp(9f);
            float pad = dp(1.5f);
            strokePaint.setShader(null);
            strokePaint.setStrokeWidth(dp(1.6f));
            strokePaint.setColor(withAlpha(c1, 0.96f));
            canvas.drawLine(pad, pad + arm, pad, pad, strokePaint);
            canvas.drawLine(pad, pad, pad + arm, pad, strokePaint);
            canvas.drawLine(w - pad - arm, h - pad, w - pad, h - pad, strokePaint);
            canvas.drawLine(w - pad, h - pad, w - pad, h - pad - arm, strokePaint);
            strokePaint.setColor(withAlpha(c2, 0.96f));
            canvas.drawLine(w - pad - arm, pad, w - pad, pad, strokePaint);
            canvas.drawLine(w - pad, pad, w - pad, pad + arm, strokePaint);
            canvas.drawLine(pad, h - pad - arm, pad, h - pad, strokePaint);
            canvas.drawLine(pad, h - pad, pad + arm, h - pad, strokePaint);
        }

        // 5c. Touch-reactive Fresnel rim glint (zero shader allocation)
        if (touchGlintAlpha > 0.02f && cachedUnitWhiteGlow != null) {
            glowPaint.setShader(cachedUnitWhiteGlow);
            glowPaint.setAlpha(Math.round(touchGlintAlpha * 165f));
            strokePaint.setShader(null);
            int gs = canvas.save();
            canvas.clipPath(clipPath);
            float gr = Math.max(dp(44f), Math.min(w, h) * 0.62f);
            canvas.translate(touchX, touchY);
            canvas.scale(gr, gr);
            canvas.drawCircle(0f, 0f, 1f, glowPaint);
            canvas.restoreToCount(gs);
            glowPaint.setAlpha(255);
        }

        // 6. Diagonal perimeter sheen sweep on expand / theme switch (cached shader)
        if (sheenProgress >= 0f && sheenProgress <= 1f) {
            if (cachedSheenShader == null || Math.abs(w - cachedSheenW) > 1f || Math.abs(h - cachedSheenH) > 1f) {
                cachedSheenW = w;
                cachedSheenH = h;
                cachedSheenShader = new LinearGradient(
                        -dp(28f), 0f, dp(28f), h * 0.7f,
                        new int[]{Color.TRANSPARENT, rgba(255, 255, 255, 0.92f), Color.TRANSPARENT},
                        null, Shader.TileMode.CLAMP
                );
            }
            float sx = -w * 0.35f + sheenProgress * w * 1.7f;
            int shSave = canvas.save();
            canvas.clipPath(clipPath);
            canvas.translate(sx, 0f);
            fillPaint.setShader(cachedSheenShader);
            fillPaint.setAlpha(Math.round((1f - sheenProgress * 0.4f) * 95f));
            canvas.drawRect(-dp(32f), -dp(4f), dp(32f), h + dp(4f), fillPaint);
            fillPaint.setShader(null);
            fillPaint.setAlpha(255);
            canvas.restoreToCount(shSave);
            strokePaint.setShader(null);
            strokePaint.setAlpha(255);
            // Fast specular border pulse peak along outer rim
            float p = (float) Math.sin(sheenProgress * Math.PI);
            strokePaint.setStrokeWidth(dp(1.4f + p * 0.8f));
            strokePaint.setColor(rgba(255, 255, 255, p * 0.62f));
            canvas.drawPath(clipPath, strokePaint);
        }
        strokePaint.setShader(null);
    }

    private void drawEdgeTab(Canvas c, float w, float h, AppTheme th) {
        float pulse = media.playing
                ? (0.68f + 0.32f * (float) Math.sin((SystemClock.elapsedRealtime() - animStartMs) * 0.005))
                : 0.72f;
        int col = withAlpha(effAccent1(th), pulse);
        fillPaint.setShader(null);
        fillPaint.setColor(col);
        float bw = dp(2.4f);
        float bh = dp(22f);
        tmpRect.set((w - bw) * 0.5f, (h - bh) * 0.5f, (w + bw) * 0.5f, (h + bh) * 0.5f);
        c.drawRoundRect(tmpRect, bw * 0.5f, bw * 0.5f, fillPaint);
    }

    private void drawPill(Canvas c, float w, float h, AppTheme th) {
        float artSize = h - dp(6f);
        float artLeft = dp(3f);
        float artTop = dp(3f);
        rArt.set(artLeft, artTop, artLeft + artSize, artTop + artSize);
        boolean artCircle = (th.art != AppTheme.ArtStyle.ITEM_SLOT);
        float artR = artCircle ? (artSize * 0.5f) : 0f;
        drawArt(c, rArt, artR, artCircle, th);

        // Theme-specific Equalizer on right
        float eqW = dp(13f);
        float eqRight = w - dp(6.5f);
        float eqLeft = eqRight - eqW;
        float eqBottom = h * 0.5f + dp(4.5f);
        float eqMidY = h * 0.5f;
        int eqCol = withAlpha(effAccent1(th), 0.98f);
        fillPaint.setShader(null);
        fillPaint.setColor(eqCol);
        double t = (SystemClock.elapsedRealtime() - animStartMs) * 0.001;
        switch (th.eq) {
            case BARS_5:
                for (int i = 0; i < 5; i++) {
                    float bh = media.playing
                            ? dp(2.2f + 7.2f * (0.5f + 0.5f * (float) Math.sin(t * (6.0 + i * 1.1) + i * 1.3)))
                            : dp(2.2f);
                    float bx = eqLeft + i * dp(2.6f);
                    tmpRect.set(bx, eqBottom - bh, bx + dp(1.6f), eqBottom);
                    c.drawRoundRect(tmpRect, dp(0.8f), dp(0.8f), fillPaint);
                }
                break;
            case BARS_4_FLAT:
                for (int i = 0; i < 4; i++) {
                    float bh = media.playing
                            ? dp(2.6f + 6.8f * (0.5f + 0.5f * (float) Math.sin(t * (5.8 + i * 0.9) + i * 1.5)))
                            : dp(2.6f);
                    float bx = eqLeft + i * dp(3.3f);
                    c.drawRect(bx, eqBottom - bh, bx + dp(2.0f), eqBottom, fillPaint);
                }
                break;
            case DOTS_3:
                for (int i = 0; i < 3; i++) {
                    float lift = media.playing
                            ? dp(3.5f * (0.5f + 0.5f * (float) Math.sin(t * 6.5 + i * 1.4)))
                            : 0f;
                    c.drawCircle(eqLeft + dp(2f) + i * dp(4.3f), eqBottom - dp(2.2f) - lift, dp(1.7f), fillPaint);
                }
                break;
            case THIN_LINES:
                for (int i = 0; i < 3; i++) {
                    float bh = media.playing
                            ? dp(2.6f + 7.0f * (0.5f + 0.5f * (float) Math.sin(t * (6.2 + i * 1.1) + i * 1.7)))
                            : dp(2.6f);
                    float bx = eqLeft + dp(1.5f) + i * dp(4.2f);
                    c.drawRect(bx, eqBottom - bh, bx + dp(1.1f), eqBottom, fillPaint);
                }
                break;
            case HYPER_CAPSULES:
                for (int i = 0; i < 4; i++) {
                    float bh = media.playing
                            ? dp(3.0f + 6.5f * (0.5f + 0.5f * (float) Math.sin(t * (6.6 + i * 0.8) + i * 1.3)))
                            : dp(3.0f);
                    float bx = eqLeft + i * dp(3.3f);
                    tmpRect.set(bx, eqMidY - bh * 0.5f, bx + dp(2.0f), eqMidY + bh * 0.5f);
                    c.drawRoundRect(tmpRect, dp(1.0f), dp(1.0f), fillPaint);
                }
                break;
            case AERO_BARS:
                for (int i = 0; i < 4; i++) {
                    float bh = media.playing
                            ? dp(2.8f + 6.8f * (0.5f + 0.5f * (float) Math.sin(t * (6.2 + i * 0.9) + i * 1.4)))
                            : dp(2.8f);
                    float bx = eqLeft + i * dp(3.3f);
                    float by = eqBottom - bh;
                    fillPaint.setColor(eqCol);
                    tmpRect.set(bx, by, bx + dp(2.1f), eqBottom);
                    c.drawRoundRect(tmpRect, dp(0.7f), dp(0.7f), fillPaint);
                    fillPaint.setColor(rgba(255, 255, 255, 0.90f));
                    c.drawRect(bx, by, bx + dp(2.1f), by + dp(1.2f), fillPaint);
                }
                break;
            case WA_WAVE:
                for (int i = 0; i < 5; i++) {
                    float bh = media.playing
                            ? dp(2.2f + 7.2f * (0.5f + 0.5f * (float) Math.sin(t * (6.2 + i * 1.1) + i * 1.2)))
                            : dp(2.6f);
                    float bx = eqLeft + i * dp(2.6f);
                    tmpRect.set(bx, eqMidY - bh * 0.5f, bx + dp(1.6f), eqMidY + bh * 0.5f);
                    c.drawRoundRect(tmpRect, dp(0.8f), dp(0.8f), fillPaint);
                }
                break;
            case YT_BARS:
                for (int i = 0; i < 3; i++) {
                    float bh = media.playing
                            ? dp(2.6f + 7.2f * (0.5f + 0.5f * (float) Math.sin(t * (5.9 + i * 1.2) + i * 1.6)))
                            : dp(2.6f);
                    float bx = eqLeft + dp(1f) + i * dp(4f);
                    float by = eqBottom - bh;
                    fillPaint.setColor(eqCol);
                    tmpRect.set(bx, by, bx + dp(2.2f), eqBottom);
                    c.drawRoundRect(tmpRect, dp(0.9f), dp(0.9f), fillPaint);
                    fillPaint.setColor(rgba(255, 255, 255, 0.92f));
                    c.drawRect(bx, by, bx + dp(2.2f), by + dp(1.2f), fillPaint);
                }
                break;
            case SILVER_CHIMES: {
                int c2 = effAccent2(th);
                for (int i = 0; i < 4; i++) {
                    float bh = media.playing
                            ? dp(2.2f + 6.0f * (0.5f + 0.5f * (float) Math.sin(t * (5.6 + i * 0.9) + i * 1.4)))
                            : dp(2.2f);
                    float bx = eqLeft + i * dp(3.3f);
                    float by = eqBottom - bh;
                    fillPaint.setColor(eqCol);
                    tmpRect.set(bx, by, bx + dp(1.5f), eqBottom);
                    c.drawRoundRect(tmpRect, dp(0.75f), dp(0.75f), fillPaint);
                    fillPaint.setColor(withAlpha(c2, 0.95f));
                    c.drawCircle(bx + dp(0.75f), by - dp(1.5f), dp(1.0f), fillPaint);
                }
                break;
            }
            case ZZZ_BLOCKS: {
                int c2 = effAccent2(th);
                for (int i = 0; i < 4; i++) {
                    float lvl = media.playing
                            ? (0.5f + 0.5f * (float) Math.sin(t * (6.8 + i * 1.1) + i * 1.5))
                            : 0.15f;
                    float bh = dp(2.6f + 7.2f * lvl);
                    float bx = eqLeft + i * dp(3.3f);
                    float by = eqBottom - bh;
                    fillPaint.setColor(eqCol);
                    tmpRect.set(bx, by, bx + dp(2.3f), eqBottom);
                    c.drawRoundRect(tmpRect, dp(0.6f), dp(0.6f), fillPaint);
                    if (lvl > 0.68f) {
                        fillPaint.setColor(withAlpha(c2, 0.98f));
                        c.drawRect(bx, by, bx + dp(2.3f), by + dp(2.1f), fillPaint);
                    }
                }
                break;
            }
            case STARLIGHT_SPIKES: {
                int c2 = effAccent2(th);
                for (int i = 0; i < 5; i++) {
                    float bh = media.playing
                            ? dp(2.2f + 7.4f * (0.5f + 0.5f * (float) Math.sin(t * (6.0 + i * 1.0) + i * 1.3)))
                            : dp(2.4f);
                    float bx = eqLeft + i * dp(2.6f);
                    fillPaint.setColor((i % 2 == 0) ? eqCol : withAlpha(c2, 0.92f));
                    tmpRect.set(bx, eqMidY - bh * 0.5f, bx + dp(1.4f), eqMidY + bh * 0.5f);
                    c.drawRoundRect(tmpRect, dp(0.7f), dp(0.7f), fillPaint);
                }
                break;
            }
            case DISCORD_VOICE: {
                int c2 = effAccent2(th);
                fillPaint.setColor(withAlpha(c2, 0.96f));
                for (int i = 0; i < 4; i++) {
                    float bh = media.playing
                            ? dp(2.8f + 6.6f * (0.5f + 0.5f * (float) Math.sin(t * (6.4 + i * 0.8) + i * 1.3)))
                            : dp(2.8f);
                    float bx = eqLeft + i * dp(3.3f);
                    tmpRect.set(bx, eqMidY - bh * 0.5f, bx + dp(1.9f), eqMidY + bh * 0.5f);
                    c.drawRoundRect(tmpRect, dp(0.95f), dp(0.95f), fillPaint);
                }
                break;
            }
            case PIXEL_BARS: {
                int c2 = effAccent2(th);
                int emerCol = rgba(23, 221, 98, 0.96f);
                int offCol = rgba(46, 56, 46, 0.35f);
                int segs = 5;
                float blk = dp(1.5f);
                float gap = dp(0.6f);
                for (int col = 0; col < 4; col++) {
                    int lvl = media.playing
                            ? Math.max(1, Math.round(1f + 4f * (0.5f + 0.5f * (float) Math.sin(t * (5.9 + col * 1.2) + col * 1.6))))
                            : 1;
                    float bx = eqLeft + col * dp(3.3f);
                    for (int s = 0; s < segs; s++) {
                        float by = eqBottom - (s + 1) * (blk + gap) + gap;
                        if (s < lvl) {
                            fillPaint.setColor(s >= 3 ? withAlpha(c2, 0.98f) : (s == 2 ? emerCol : eqCol));
                        } else {
                            fillPaint.setColor(offCol);
                        }
                        c.drawRect(bx, by, bx + dp(2.0f), by + blk, fillPaint);
                    }
                }
                break;
            }
            case MOOD_BARS: {
                int c2 = effAccent2(th);
                for (int i = 0; i < 4; i++) {
                    float bh = media.playing
                            ? dp(2.8f + 6.6f * (0.5f + 0.5f * (float) Math.sin(t * (6.2 + i * 0.9) + i * 1.4)))
                            : dp(2.8f);
                    float bx = eqLeft + i * dp(3.3f);
                    fillPaint.setColor((i % 2 == 0) ? eqCol : withAlpha(c2, 0.92f));
                    tmpRect.set(bx, eqMidY - bh * 0.5f, bx + dp(2.1f), eqMidY + bh * 0.5f);
                    c.drawRoundRect(tmpRect, dp(1.05f), dp(1.05f), fillPaint);
                }
                break;
            }
            case MYTHIC_BLADES: {
                int c2 = effAccent2(th);
                int[] bladeCols = new int[]{eqCol, withAlpha(c2, 0.96f), rgba(156, 61, 255, 0.96f), rgba(255, 120, 41, 0.96f)};
                for (int i = 0; i < 4; i++) {
                    float bh = media.playing
                            ? dp(3.2f + 7.4f * (0.5f + 0.5f * (float) Math.sin(t * (6.4 + i * 1.0) + i * 1.35)))
                            : dp(3.2f);
                    float bx = eqLeft + i * dp(3.3f);
                    float mid = bx + dp(1.1f);
                    float half = bh * 0.5f;
                    int col = bladeCols[i];
                    drawTri(c, mid, eqMidY - half, bx, eqMidY, mid, eqMidY + half, col);
                    drawTri(c, mid, eqMidY - half, mid, eqMidY + half, bx + dp(2.2f), eqMidY, col);
                    fillPaint.setColor(rgba(255, 255, 255, 0.86f));
                    c.drawCircle(mid, eqMidY, dp(0.58f), fillPaint);
                }
                break;
            }
            case RADAR_PING: {
                int c2 = effAccent2(th);
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.8f));
                strokePaint.setColor(withAlpha(c2, 0.48f));
                c.drawLine(eqLeft, eqBottom + dp(0.5f), eqLeft + dp(12.2f), eqBottom + dp(0.5f), strokePaint);
                for (int i = 0; i < 4; i++) {
                    float bh = media.playing
                            ? dp(2.4f + 6.8f * (0.5f + 0.5f * (float) Math.sin(t * (6.2 + i * 1.0) + i * 1.5)))
                            : dp(2.4f);
                    float bx = eqLeft + i * dp(3.3f);
                    float by = eqBottom - bh;
                    fillPaint.setColor(withAlpha(c2, 0.94f));
                    c.drawRect(bx, by, bx + dp(1.8f), eqBottom, fillPaint);
                    fillPaint.setColor(eqCol);
                    c.drawRect(bx, by, bx + dp(1.8f), by + dp(1.1f), fillPaint);
                }
                break;
            }
            case VU_METER: {
                int segs = 5;
                float segH = dp(1.4f);
                float segGap = dp(0.75f);
                for (int col = 0; col < 3; col++) {
                    int lvl = media.playing
                            ? Math.round(1f + 4f * (0.5f + 0.5f * (float) Math.sin(t * (5.8 + col * 1.4) + col * 1.9)))
                            : 1;
                    float bx = eqLeft + dp(0.5f) + col * dp(4.2f);
                    for (int s = 0; s < segs; s++) {
                        float by = eqBottom - (s + 1) * (segH + segGap) + segGap;
                        if (s < lvl) {
                            if (s == segs - 1) {
                                fillPaint.setColor(rgba(235, 70, 42, 0.98f));
                            } else if (s == segs - 2) {
                                fillPaint.setColor(rgba(250, 198, 86, 0.98f));
                            } else {
                                fillPaint.setColor(withAlpha(effAccent1(th), 0.96f));
                            }
                        } else {
                            fillPaint.setColor(rgba(232, 168, 72, 0.16f));
                        }
                        c.drawRect(bx, by, bx + dp(2.9f), by + segH, fillPaint);
                    }
                }
                break;
            }
            default: // BARS_3
                for (int i = 0; i < 3; i++) {
                    float bh = media.playing
                            ? dp(2.8f + 6.5f * (0.5f + 0.5f * (float) Math.sin(t * (5.6 + i * 1.1) + i * 1.8)))
                            : dp(2.6f);
                    float bx = eqLeft + dp(1f) + i * dp(4f);
                    tmpRect.set(bx, eqBottom - bh, bx + dp(2.2f), eqBottom);
                    c.drawRoundRect(tmpRect, dp(1.1f), dp(1.1f), fillPaint);
                }
                break;
        }

        // Single-line compact scrolling title
        float textLeft = rArt.right + dp(6f);
        float textRight = eqLeft - dp(4f);
        if (ghostMode) {
            fillPaint.setColor(Color.rgb(251, 191, 36));
            c.drawCircle(textRight - dp(2f), h * 0.5f, dp(2.2f), fillPaint);
            textRight -= dp(6f);
        }
        String label;
        if (media.connected && !media.title.isEmpty()) {
            label = media.artist.isEmpty() ? media.title : (media.title + " - " + media.artist);
        } else {
            label = "GlassPlay";
        }
        textPaint.setTypeface(tfBold(th));
        textPaint.setTextSize(textDp(th, prefs.pillSize == AppPrefs.SIZE_NANO ? 9.5f : (prefs.pillSize == AppPrefs.SIZE_NORMAL ? 11.5f : 10.5f)));
        textPaint.setColor(th.textMain);
        textPaint.setShadowLayer(th.isLight ? 0f : dp(1.5f), 0f, dp(0.6f), rgba(0, 0, 0, 0.55f));
        textPaint.setTextAlign(Paint.Align.LEFT);

        Paint.FontMetrics fm = textPaint.getFontMetrics();
        float baseY = h * 0.5f - (fm.ascent + fm.descent) * 0.5f;
        drawMarqueeText(c, label, textLeft, textRight, dp(1f), h - dp(1f), baseY);
        textPaint.clearShadowLayer();
    }

    private void drawCard(Canvas c, float w, AppTheme th) {
        int c1 = effAccent1(th);
        int c2 = effAccent2(th);

        // Cover Art (38dp styled per theme)
        rArt.set(dp(10f), dp(10f), dp(48f), dp(48f));
        boolean artCircle = (th.art == AppTheme.ArtStyle.CIRCLE
                || th.art == AppTheme.ArtStyle.WA_AVATAR
                || th.art == AppTheme.ArtStyle.POCKET_WATCH
                || th.art == AppTheme.ArtStyle.DISCORD_AVATAR);
        float artR;
        switch (th.art) {
            case CIRCLE:
            case WA_AVATAR:
            case POCKET_WATCH:
            case DISCORD_AVATAR:
                artR = rArt.width() * 0.5f;
                break;
            case VINYL:
            case FRAMED:
            case CASSETTE_REEL:
                artR = dp(4.0f);
                break;
            case NEON_FRAME:
                artR = dp(3f);
                break;
            case HYPER_SQUIRCLE:
                artR = dp(12.5f);
                break;
            case AERO_JEWEL:
                artR = dp(5f);
                break;
            case YT_DISC:
            case STELLAR_ORB:
                artR = dp(6f);
                break;
            case ZZZ_TAPE:
                artR = dp(4.5f);
                break;
            case ITEM_SLOT:
                artR = 0f;
                break;
            case TAC_RETICLE:
                artR = dp(2.5f);
                break;
            case CRYSTAL_PORTRAIT:
                artR = dp(8f);
                break;
            case HERO_FRAME:
                artR = dp(5.5f);
                break;
            default:
                artR = dp(9f);
                break;
        }
        drawArt(c, rArt, artR, artCircle, th);

        // Top-right mini action buttons (Ghost & Settings)
        rGhost.set(w - dp(54f), dp(10f), w - dp(34f), dp(30f));
        rSettings.set(w - dp(30f), dp(10f), w - dp(10f), dp(30f));
        drawMiniCircleBtn(c, rGhost, ghostMode, th, "G");
        drawMiniCircleBtn(c, rSettings, mode == Mode.SETTINGS, th, "S");

        // Title & Artist
        float tx = rArt.right + dp(8f);
        float tr = rGhost.left - dp(6f);
        rTitle.set(tx, dp(10f), tr, dp(30f));

        String title = (media.connected && !media.title.isEmpty()) ? media.title : "Sin reproducción";
        String artist = media.connected ? (media.artist.isEmpty() ? "Música" : media.artist) : "Abre tu música";

        float te = trackAnimT * trackAnimT * (3f - 2f * trackAnimT);
        float slideDx = (trackAnimT < 0.999f) ? ((1f - te) * dp(11f) * trackSlideDir) : 0f;
        float tcAlpha = (trackAnimT < 0.999f) ? Math.max(0.05f, te) : 1f;

        textPaint.setTypeface(tfBold(th));
        textPaint.setTextSize(textDp(th, 12f));
        textPaint.setColor(withAlpha(th.textMain, Color.alpha(th.textMain) / 255f * tcAlpha));
        textPaint.setShadowLayer(th.isLight || tcAlpha < 0.4f ? 0f : dp(2f), 0f, dp(0.7f), rgba(0, 0, 0, 0.5f * tcAlpha));
        textPaint.setTextAlign(Paint.Align.LEFT);
        drawMarqueeText(c, title, tx + slideDx, tr, dp(8f), dp(31f), dp(25f));
        textPaint.clearShadowLayer();

        textPaint.setTypeface(tfRegular(th));
        textPaint.setTextSize(textDp(th, 9.8f));
        textPaint.setColor(withAlpha(th.textSub, Color.alpha(th.textSub) / 255f * tcAlpha));
        drawMarqueeText(c, artist, tx + slideDx * 0.65f, tr, dp(29f), dp(45f), dp(39f));

        // Theme-specific Progress Bar
        rProgress.set(dp(10f), dp(53f), w - dp(10f), dp(66f));
        long pos = media.extrapolatedPositionMs();
        long dur = media.durationMs;
        float ratio = dur > 0L ? clamp01(pos / (float) dur) : 0f;
        float rcy = rProgress.centerY();
        fillPaint.setShader(null);
        strokePaint.setShader(null);

        switch (th.progress) {
            case LED_SEGMENTS: {
                int count = 20;
                float gap = dp(2f);
                float segW = (rProgress.width() - gap * (count - 1)) / count;
                float segH = dp(4.5f);
                int lit = Math.round(ratio * count);
                for (int i = 0; i < count; i++) {
                    float sx = rProgress.left + i * (segW + gap);
                    tmpRect.set(sx, rcy - segH * 0.5f, sx + segW, rcy + segH * 0.5f);
                    if (i < lit) {
                        fillPaint.setColor(withAlpha(lerpColor(c1, c2, i / (float) (count - 1)), 0.96f));
                    } else {
                        fillPaint.setColor(th.railBg);
                    }
                    c.drawRoundRect(tmpRect, dp(1.2f), dp(1.2f), fillPaint);
                }
                break;
            }
            case HAIRLINE_TICK: {
                float railH = dp(1.6f);
                c.drawRect(rProgress.left, rcy - railH * 0.5f, rProgress.right, rcy + railH * 0.5f, fillPaintWith(th.railBg));
                if (ratio > 0.002f) {
                    float fx = rProgress.left + Math.max(dp(2f), rProgress.width() * ratio);
                    c.drawRect(rProgress.left, rcy - railH * 0.5f, fx, rcy + railH * 0.5f, fillPaintWith(withAlpha(c1, 0.98f)));
                    c.drawRect(fx - dp(0.9f), rcy - dp(4.2f), fx + dp(0.9f), rcy + dp(4.2f), fillPaintWith(Color.WHITE));
                }
                break;
            }
            case TICKED: {
                float railH = dp(3.4f);
                tmpRect.set(rProgress.left, rcy - railH * 0.5f, rProgress.right, rcy + railH * 0.5f);
                c.drawRoundRect(tmpRect, dp(1.5f), dp(1.5f), fillPaintWith(th.railBg));
                strokePaint.setStrokeWidth(dp(0.8f));
                strokePaint.setColor(rgba(255, 255, 255, 0.22f));
                for (int i = 1; i < 8; i++) {
                    float txm = rProgress.left + rProgress.width() * (i / 8f);
                    c.drawLine(txm, rcy - dp(3.5f), txm, rcy + dp(3.5f), strokePaint);
                }
                if (ratio > 0.002f) {
                    float fw = Math.max(railH, rProgress.width() * ratio);
                    tmpRect.set(rProgress.left, rcy - railH * 0.5f, rProgress.left + fw, rcy + railH * 0.5f);
                    c.drawRoundRect(tmpRect, dp(1.5f), dp(1.5f), fillPaintWith(withAlpha(c1, 0.96f)));
                }
                break;
            }
            case HYPER_WAVE: {
                float railH = dp(2.8f);
                float fillX = rProgress.left + rProgress.width() * ratio;
                if (fillX < rProgress.right - dp(1f)) {
                    tmpRect.set(fillX, rcy - railH * 0.5f, rProgress.right, rcy + railH * 0.5f);
                    c.drawRoundRect(tmpRect, railH * 0.5f, railH * 0.5f, fillPaintWith(th.railBg));
                }
                if (fillX - rProgress.left > dp(1.5f)) {
                    float amp = media.playing ? dp(2.3f) : 0f;
                    float phase = (float) ((SystemClock.elapsedRealtime() - animStartMs) * 0.006);
                    float step = dp(3.0f);
                    float invPeriod = 1f / dp(4.5f);
                    strokePaint.setStrokeWidth(dp(2.3f));
                    strokePaint.setColor(withAlpha(c1, 0.98f));
                    wavePath.reset();
                    float x = rProgress.left;
                    wavePath.moveTo(x, rcy + amp * (float) Math.sin(-phase));
                    while (x < fillX) {
                        x = Math.min(fillX, x + step);
                        float ny = rcy + amp * (float) Math.sin((x - rProgress.left) * invPeriod - phase);
                        wavePath.lineTo(x, ny);
                    }
                    c.drawPath(wavePath, strokePaint);
                }
                // Vertical capsule thumb
                float cw = dp(3.4f);
                float ch = dp(9.5f);
                tmpRect.set(fillX - cw * 0.5f, rcy - ch * 0.5f, fillX + cw * 0.5f, rcy + ch * 0.5f);
                c.drawRoundRect(tmpRect, cw * 0.5f, cw * 0.5f, fillPaintWith(Color.WHITE));
                break;
            }
            case ANALOG_SCALE: {
                float railH = dp(2.8f);
                tmpRect.set(rProgress.left, rcy - railH * 0.5f, rProgress.right, rcy + railH * 0.5f);
                c.drawRoundRect(tmpRect, dp(1.4f), dp(1.4f), fillPaintWith(th.railBg));
                // 15 alternating brass calibration tick marks
                strokePaint.setStrokeWidth(dp(0.75f));
                strokePaint.setColor(rgba(232, 184, 102, 0.42f));
                int ticks = 14;
                for (int i = 0; i <= ticks; i++) {
                    float txm = rProgress.left + rProgress.width() * (i / (float) ticks);
                    float half = (i % 2 == 0) ? dp(4.2f) : dp(2.4f);
                    c.drawLine(txm, rcy - half, txm, rcy + half, strokePaint);
                }
                if (ratio > 0.002f) {
                    float fw = Math.max(dp(2f), rProgress.width() * ratio);
                    tmpRect.set(rProgress.left, rcy - railH * 0.5f, rProgress.left + fw, rcy + railH * 0.5f);
                    c.drawRoundRect(tmpRect, dp(1.4f), dp(1.4f), fillPaintWith(withAlpha(c1, 0.94f)));
                }
                // Classic red-orange tuning needle
                float nx = rProgress.left + rProgress.width() * ratio;
                tmpRect.set(nx - dp(1.0f), rcy - dp(5.2f), nx + dp(1.0f), rcy + dp(5.2f));
                c.drawRoundRect(tmpRect, dp(0.8f), dp(0.8f), fillPaintWith(rgba(235, 70, 42, 0.98f)));
                break;
            }
            case AERO_GLOSS: {
                float railH = dp(4.4f);
                tmpRect.set(rProgress.left, rcy - railH * 0.5f, rProgress.right, rcy + railH * 0.5f);
                c.drawRoundRect(tmpRect, railH * 0.5f, railH * 0.5f, fillPaintWith(th.railBg));
                strokePaint.setStrokeWidth(dp(0.75f));
                strokePaint.setColor(rgba(255, 255, 255, 0.36f));
                c.drawRoundRect(tmpRect, railH * 0.5f, railH * 0.5f, strokePaint);
                if (ratio > 0.002f) {
                    float fw = Math.max(railH, rProgress.width() * ratio);
                    // Deep cobalt bottom half
                    tmpRect.set(rProgress.left, rcy - railH * 0.5f, rProgress.left + fw, rcy + railH * 0.5f);
                    c.drawRoundRect(tmpRect, railH * 0.5f, railH * 0.5f, fillPaintWith(withAlpha(c2, 0.95f)));
                    // Bright sky-cyan top half for 3D split-gloss look
                    tmpRect.set(rProgress.left, rcy - railH * 0.5f, rProgress.left + fw, rcy);
                    c.drawRoundRect(tmpRect, railH * 0.25f, railH * 0.25f, fillPaintWith(withAlpha(c1, 0.95f)));
                }
                break;
            }
            case WA_VOICE_WAVE: {
                final float[] wave = new float[]{
                        0.30f, 0.52f, 0.85f, 0.45f, 0.68f, 0.95f, 0.72f, 0.38f,
                        0.60f, 0.88f, 1.00f, 0.64f, 0.42f, 0.78f, 0.92f, 0.55f,
                        0.35f, 0.70f, 0.86f, 0.50f, 0.94f, 0.76f, 0.40f, 0.62f
                };
                int count = wave.length;
                float gap = dp(2.0f);
                float barW = Math.max(dp(1.2f), (rProgress.width() - gap * (count - 1)) / count);
                for (int i = 0; i < count; i++) {
                    float frac = i / (float) (count - 1);
                    float bx = rProgress.left + i * (barW + gap);
                    float bh = dp(2.4f + 7.6f * wave[i]);
                    tmpRect.set(bx, rcy - bh * 0.5f, bx + barW, rcy + bh * 0.5f);
                    fillPaint.setColor(frac <= ratio ? withAlpha(c1, 0.96f) : th.railBg);
                    c.drawRoundRect(tmpRect, barW * 0.5f, barW * 0.5f, fillPaint);
                }
                // Signature WhatsApp blue read-receipt scrubber dot
                float txDot = rProgress.left + rProgress.width() * ratio;
                fillPaint.setColor(withAlpha(c2, 0.99f));
                c.drawCircle(txDot, rcy, dp(3.6f), fillPaint);
                strokePaint.setStrokeWidth(dp(0.8f));
                strokePaint.setColor(rgba(11, 20, 26, 0.65f));
                c.drawCircle(txDot, rcy, dp(3.6f), strokePaint);
                break;
            }
            case SOLID_SPOTIFY: {
                float railH = dp(3.4f);
                tmpRect.set(rProgress.left, rcy - railH * 0.5f, rProgress.right, rcy + railH * 0.5f);
                c.drawRoundRect(tmpRect, railH * 0.5f, railH * 0.5f, fillPaintWith(th.railBg));
                if (ratio > 0.002f) {
                    float fw = Math.max(railH, rProgress.width() * ratio);
                    tmpRect.set(rProgress.left, rcy - railH * 0.5f, rProgress.left + fw, rcy + railH * 0.5f);
                    c.drawRoundRect(tmpRect, railH * 0.5f, railH * 0.5f, fillPaintWith(withAlpha(c1, 0.98f)));
                }
                break;
            }
            case YT_RED_BAR: {
                float railH = dp(2.6f);
                tmpRect.set(rProgress.left, rcy - railH * 0.5f, rProgress.right, rcy + railH * 0.5f);
                c.drawRoundRect(tmpRect, railH * 0.5f, railH * 0.5f, fillPaintWith(th.railBg));
                if (ratio > 0.002f) {
                    float fw = Math.max(railH, rProgress.width() * ratio);
                    tmpRect.set(rProgress.left, rcy - railH * 0.5f, rProgress.left + fw, rcy + railH * 0.5f);
                    c.drawRoundRect(tmpRect, railH * 0.5f, railH * 0.5f, fillPaintWith(withAlpha(c1, 0.98f)));
                }
                // Always-visible YouTube Red circular scrub dot
                float txDot = rProgress.left + rProgress.width() * ratio;
                fillPaint.setShader(null);
                fillPaint.setColor(withAlpha(c1, 0.99f));
                c.drawCircle(txDot, rcy, dp(3.8f), fillPaint);
                break;
            }
            case ORNATE_RAIL: {
                float railH = dp(2.8f);
                tmpRect.set(rProgress.left, rcy - railH * 0.5f, rProgress.right, rcy + railH * 0.5f);
                c.drawRoundRect(tmpRect, railH * 0.5f, railH * 0.5f, fillPaintWith(th.railBg));
                if (ratio > 0.002f) {
                    float fw = Math.max(railH, rProgress.width() * ratio);
                    tmpRect.set(rProgress.left, rcy - railH * 0.5f, rProgress.left + fw, rcy + railH * 0.5f);
                    int startCol = withAlpha(c1, 0.95f);
                    int endCol = withAlpha(c2, 0.98f);
                    if (cachedProgShader == null || Math.abs(fw - cachedProgW) > 1.0f
                            || startCol != cachedProgStart || endCol != cachedProgEnd) {
                        cachedProgW = fw;
                        cachedProgStart = startCol;
                        cachedProgEnd = endCol;
                        cachedProgShader = new LinearGradient(
                                tmpRect.left, 0f, tmpRect.right, 0f,
                                startCol, endCol, Shader.TileMode.CLAMP
                        );
                    }
                    fillPaint.setShader(cachedProgShader);
                    c.drawRoundRect(tmpRect, railH * 0.5f, railH * 0.5f, fillPaint);
                    fillPaint.setShader(null);
                }
                // Silver diamond end-caps
                fillPaint.setColor(withAlpha(c1, 0.80f));
                for (float ex : new float[]{rProgress.left, rProgress.right}) {
                    iconPath.reset();
                    iconPath.moveTo(ex, rcy - dp(2f));
                    iconPath.lineTo(ex + dp(1.8f), rcy);
                    iconPath.lineTo(ex, rcy + dp(2f));
                    iconPath.lineTo(ex - dp(1.8f), rcy);
                    iconPath.close();
                    c.drawPath(iconPath, fillPaint);
                }
                float txDot = rProgress.left + rProgress.width() * ratio;
                float dr = dp(3.8f);
                iconPath.reset();
                iconPath.moveTo(txDot, rcy - dr);
                iconPath.lineTo(txDot + dr, rcy);
                iconPath.lineTo(txDot, rcy + dr);
                iconPath.lineTo(txDot - dr, rcy);
                iconPath.close();
                fillPaint.setColor(withAlpha(c2, 0.99f));
                c.drawPath(iconPath, fillPaint);
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.75f));
                strokePaint.setColor(rgba(255, 250, 235, 0.78f));
                c.drawPath(iconPath, strokePaint);
                fillPaint.setColor(rgba(255, 248, 224, 0.95f));
                c.drawCircle(txDot, rcy, dp(1.0f), fillPaint);
                break;
            }
            case ZZZ_HAZARD: {
                float railH = dp(4.4f);
                tmpRect.set(rProgress.left, rcy - railH * 0.5f, rProgress.right, rcy + railH * 0.5f);
                c.drawRoundRect(tmpRect, dp(1.5f), dp(1.5f), fillPaintWith(th.railBg));
                if (ratio > 0.002f) {
                    float fw = Math.max(railH, rProgress.width() * ratio);
                    tmpRect.set(rProgress.left, rcy - railH * 0.5f, rProgress.left + fw, rcy + railH * 0.5f);
                    c.drawRoundRect(tmpRect, dp(1.5f), dp(1.5f), fillPaintWith(withAlpha(c1, 0.98f)));
                    strokePaint.setShader(null);
                    strokePaint.setStrokeWidth(dp(1.4f));
                    strokePaint.setColor(rgba(20, 20, 22, 0.55f));
                    for (float nx = tmpRect.left + dp(4.5f); nx < tmpRect.right - dp(1.5f); nx += dp(7f)) {
                        c.drawLine(nx, tmpRect.top, nx - dp(2.4f), tmpRect.bottom, strokePaint);
                    }
                }
                // Pitch-black outer housing border
                tmpRect.set(rProgress.left, rcy - railH * 0.5f, rProgress.right, rcy + railH * 0.5f);
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(1.0f));
                strokePaint.setColor(rgba(0, 0, 0, 0.88f));
                c.drawRoundRect(tmpRect, dp(1.5f), dp(1.5f), strokePaint);
                float txDot = rProgress.left + rProgress.width() * ratio;
                fillPaint.setColor(withAlpha(c2, 0.99f));
                c.drawRect(txDot - dp(1.7f), rcy - dp(4.5f), txDot + dp(1.7f), rcy + dp(4.5f), fillPaint);
                strokePaint.setStrokeWidth(dp(0.8f));
                strokePaint.setColor(rgba(255, 255, 255, 0.88f));
                c.drawLine(txDot, rcy - dp(3.7f), txDot, rcy + dp(3.7f), strokePaint);
                break;
            }
            case WARP_TRAIL: {
                // Upgraded Astral Express Train on Starlight Railway Track
                float rx = rProgress.left;
                float rw = rProgress.width();
                float railTopY = rcy + dp(2.2f);
                float railBotY = rcy + dp(3.4f);
                float tSec = (SystemClock.elapsedRealtime() - animStartMs) * 0.001f;
                float shimmer = media.playing ? (0.88f + 0.12f * (float) Math.sin(tSec * 5.0f)) : 0.92f;

                // 1. Subtle starlight railway cross-ties + twin tracks + 0%/100% station star nodes
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.65f));
                strokePaint.setColor(withAlpha(c1, 0.16f));
                for (float txTie = rx + dp(3f); txTie < rx + rw - dp(2.5f); txTie += dp(8.5f)) {
                    c.drawLine(txTie, railTopY - dp(0.25f), txTie, railBotY + dp(0.25f), strokePaint);
                }
                strokePaint.setStrokeWidth(dp(0.8f));
                strokePaint.setColor(withAlpha(c1, 0.44f));
                c.drawLine(rx, railTopY, rx + rw, railTopY, strokePaint);
                strokePaint.setColor(withAlpha(c2, 0.28f));
                c.drawLine(rx, railBotY, rx + rw, railBotY, strokePaint);
                float stY = (railTopY + railBotY) * 0.5f;
                float sd = dp(1.7f);
                for (float sx : new float[]{rx, rx + rw}) {
                    drawTri(c, sx, stY - sd, sx + sd, stY, sx, stY + sd, withAlpha(c1, 0.80f));
                    drawTri(c, sx, stY - sd, sx, stY + sd, sx - sd, stY, withAlpha(c1, 0.80f));
                }

                // Compute train geometry so comet trail locks cleanly behind rear car
                float txDot = rx + rw * ratio;
                float locoW = dp(17.5f);
                float locoH = dp(6.2f);
                float locoRight = Math.max(rx + dp(6f), Math.min(rx + rw, txDot));
                float locoLeft = Math.max(rx, locoRight - locoW);
                float bodyW = Math.max(dp(4.5f), locoRight - locoLeft);
                float bodyTop = railTopY - locoH - dp(0.6f);

                float carW = dp(11.5f);
                float carH = dp(5.4f);
                float carGap = dp(1.8f);
                float carTop = railTopY - carH - dp(0.6f);

                int visibleCars = 0;
                float probeRight = locoLeft - carGap;
                for (int ci = 0; ci < 3; ci++) {
                    if (probeRight - carW < rx) break;
                    visibleCars++;
                    probeRight -= carW + carGap;
                }
                float tailX = visibleCars > 0 ? (probeRight + carGap) : locoLeft;

                // 2. Tapered comet warp trail (violet -> cyan -> gold) + drifting sparks (zero-rebuild cached shaders)
                float trailY = railTopY - dp(2.0f);
                if (tailX > rx + dp(1.5f)) {
                    if (cachedWarpAura == null || cachedWarpCore == null
                            || Math.abs(tailX - cachedWarpTailX) > 1.0f
                            || c1 != cachedWarpTrailC1 || c2 != cachedWarpTrailC2) {
                        cachedWarpTailX = tailX;
                        cachedWarpTrailC1 = c1;
                        cachedWarpTrailC2 = c2;
                        cachedWarpAura = new LinearGradient(
                                rx, trailY, tailX, trailY,
                                new int[]{rgba(115, 82, 224, 0f), withAlpha(c2, 0.24f), withAlpha(c1, 0.36f)},
                                new float[]{0f, 0.55f, 1f}, Shader.TileMode.CLAMP);
                        cachedWarpCore = new LinearGradient(
                                rx, trailY, tailX, trailY,
                                new int[]{rgba(140, 102, 245, 0.08f), withAlpha(c2, 0.78f), withAlpha(c1, 0.98f)},
                                new float[]{0f, 0.52f, 1f}, Shader.TileMode.CLAMP);
                    }
                    fillPaint.setAlpha(Math.round(shimmer * 255f));
                    fillPaint.setShader(cachedWarpAura);
                    iconPath.reset();
                    iconPath.moveTo(rx, trailY);
                    iconPath.lineTo(tailX, trailY - dp(2.4f));
                    iconPath.lineTo(tailX, trailY + dp(2.4f));
                    iconPath.close();
                    c.drawPath(iconPath, fillPaint);

                    fillPaint.setShader(cachedWarpCore);
                    iconPath.reset();
                    iconPath.moveTo(rx, trailY - dp(0.15f));
                    iconPath.lineTo(tailX, trailY - dp(0.9f));
                    iconPath.lineTo(tailX, trailY + dp(0.85f));
                    iconPath.close();
                    c.drawPath(iconPath, fillPaint);
                    fillPaint.setShader(null);
                    fillPaint.setAlpha(255);

                    float trailLen = tailX - rx;
                    for (int si = 0; si < 5; si++) {
                        float ph = media.playing
                                ? ((tSec * 0.65f + si * 0.20f) % 1.0f)
                                : (0.12f + si * 0.19f);
                        float spx = tailX - ph * trailLen;
                        float spy = trailY + (float) Math.sin(si * 2.3f + 0.8f) * dp(0.9f + ph * 1.1f);
                        float fade = Math.max(0f, 1f - ph);
                        fillPaint.setColor(withAlpha((si % 2 == 0) ? c1 : c2, fade * 0.90f * shimmer));
                        c.drawCircle(spx, spy, dp(0.48f + fade * 0.56f), fillPaint);
                    }
                }

                int navyTop = rgba(21, 34, 69, 0.99f);
                int navyBot = rgba(6, 9, 20, 0.99f);
                int crimson = rgba(220, 50, 72, 0.98f);
                int ivoryCream = rgba(250, 240, 214, 0.97f);
                int winGlow = rgba(255, 230, 143, 0.94f * shimmer);
                int railWinGlow = rgba(255, 224, 128, 0.16f * shimmer);
                int bogieDark = rgba(13, 18, 36, 0.95f);

                float hullBotY = railTopY - dp(0.6f);
                if (cachedWarpHull == null || Math.abs(bodyTop - cachedWarpHullTop) > 0.5f
                        || Math.abs(hullBotY - cachedWarpHullBot) > 0.5f) {
                    cachedWarpHullTop = bodyTop;
                    cachedWarpHullBot = hullBotY;
                    cachedWarpHull = new LinearGradient(0f, bodyTop, 0f, hullBotY, navyTop, navyBot, Shader.TileMode.CLAMP);
                }

                // 3. Coupled passenger carriages (shared cached hull shader)
                float cRight = locoLeft - carGap;
                for (int ci = 0; ci < visibleCars; ci++) {
                    float cLeft = cRight - carW;
                    fillPaint.setShader(null);
                    fillPaint.setColor(rgba(5, 8, 18, 0.65f));
                    c.drawRect(cRight, carTop + dp(1.0f), cRight + carGap, carTop + carH - dp(0.5f), fillPaint);
                    strokePaint.setStrokeWidth(dp(0.85f));
                    strokePaint.setColor(withAlpha(c1, 0.90f));
                    c.drawLine(cRight, railTopY - dp(1.7f), cRight + carGap, railTopY - dp(1.7f), strokePaint);
                    strokePaint.setStrokeWidth(dp(0.6f));
                    strokePaint.setColor(withAlpha(c1, 0.45f));
                    c.drawLine(cRight + dp(0.2f), carTop + dp(0.9f), cRight + carGap - dp(0.2f), carTop + dp(0.9f), strokePaint);

                    // Warm light reflection spilled on rail
                    tmpRect.set(cLeft + dp(0.6f), railTopY - dp(0.6f), cRight - dp(0.6f), railTopY + dp(1.3f));
                    fillPaint.setColor(railWinGlow);
                    c.drawOval(tmpRect, fillPaint);

                    tmpRect.set(cLeft, carTop, cRight, carTop + carH);
                    fillPaint.setShader(cachedWarpHull);
                    c.drawRoundRect(tmpRect, dp(1f), dp(1f), fillPaint);
                    fillPaint.setShader(null);
                    // Ivory roof + gold trim + crimson waist stripe
                    fillPaint.setColor(ivoryCream);
                    c.drawRect(cLeft + dp(0.6f), carTop, cRight - dp(0.6f), carTop + dp(1.05f), fillPaint);
                    strokePaint.setStrokeWidth(dp(0.55f));
                    strokePaint.setColor(withAlpha(c1, 0.85f));
                    c.drawLine(cLeft + dp(0.6f), carTop + dp(1.1f), cRight - dp(0.6f), carTop + dp(1.1f), strokePaint);
                    fillPaint.setColor(crimson);
                    c.drawRect(cLeft + dp(0.4f), carTop + carH * 0.62f, cRight - dp(0.4f), carTop + carH * 0.80f, fillPaint);
                    strokePaint.setColor(withAlpha(c1, 0.65f));
                    c.drawRoundRect(tmpRect, dp(1f), dp(1f), strokePaint);
                    // 3 warm-amber glowing windows
                    fillPaint.setColor(winGlow);
                    for (int wi = 0; wi < 3; wi++) {
                        float wx = cLeft + dp(1.6f) + wi * dp(3.15f);
                        c.drawRect(wx, carTop + dp(1.6f), wx + dp(2.0f), carTop + dp(3.0f), fillPaint);
                    }
                    // Double bogie wheels
                    for (float bx : new float[]{cLeft + dp(1.3f), cRight - dp(4.3f)}) {
                        fillPaint.setColor(bogieDark);
                        c.drawRect(bx, railTopY - dp(0.85f), bx + dp(3.0f), railTopY - dp(0.1f), fillPaint);
                        fillPaint.setColor(withAlpha(c1, 0.95f));
                        c.drawCircle(bx + dp(0.7f), railTopY - dp(0.1f), dp(0.62f), fillPaint);
                        c.drawCircle(bx + dp(2.3f), railTopY - dp(0.1f), dp(0.62f), fillPaint);
                    }
                    cRight = cLeft - carGap;
                }

                // 4. Refined Two-Tier Locomotive (cached beam & hull shaders)
                float noseTipX = Math.min(rx + rw + dp(4.5f), locoRight + dp(4.4f));
                float hlY = bodyTop + locoH * 0.56f;
                float beamEnd = Math.min(rx + rw + dp(10f), noseTipX + dp(15f));
                if (beamEnd > noseTipX + dp(1.5f)) {
                    if (cachedWarpBeam == null || Math.abs(beamEnd - cachedWarpBeamEnd) > 1.0f
                            || c1 != cachedWarpBeamC1 || c2 != cachedWarpBeamC2) {
                        cachedWarpBeamEnd = beamEnd;
                        cachedWarpBeamC1 = c1;
                        cachedWarpBeamC2 = c2;
                        cachedWarpBeam = new LinearGradient(
                                noseTipX - dp(0.8f), hlY, beamEnd, hlY,
                                new int[]{withAlpha(c2, 0.42f), withAlpha(c1, 0.16f), withAlpha(c2, 0f)},
                                new float[]{0f, 0.55f, 1f}, Shader.TileMode.CLAMP);
                    }
                    fillPaint.setAlpha(Math.round(shimmer * 255f));
                    fillPaint.setShader(cachedWarpBeam);
                    iconPath.reset();
                    iconPath.moveTo(noseTipX - dp(0.4f), hlY - dp(0.45f));
                    iconPath.lineTo(beamEnd, hlY - dp(3.9f));
                    iconPath.lineTo(beamEnd, hlY + dp(3.3f));
                    iconPath.close();
                    c.drawPath(iconPath, fillPaint);
                    fillPaint.setShader(null);
                    fillPaint.setAlpha(255);
                }

                float hoodTop = bodyTop + dp(1.15f);
                fillPaint.setShader(cachedWarpHull);
                tmpRect.set(locoLeft, hoodTop, locoRight, hullBotY);
                c.drawRoundRect(tmpRect, dp(1.1f), dp(1.1f), fillPaint);
                if (bodyW >= dp(8.5f)) {
                    float cabW = Math.min(dp(10f), bodyW * 0.56f);
                    tmpRect.set(locoLeft, bodyTop, locoLeft + cabW, hullBotY);
                    c.drawRoundRect(tmpRect, dp(1.2f), dp(1.2f), fillPaint);
                    fillPaint.setShader(null);
                    fillPaint.setColor(ivoryCream);
                    c.drawRect(locoLeft + dp(0.6f), bodyTop, locoLeft + cabW - dp(0.6f), bodyTop + dp(1.05f), fillPaint);
                    strokePaint.setStrokeWidth(dp(0.6f));
                    strokePaint.setColor(withAlpha(c1, 0.88f));
                    c.drawLine(locoLeft + dp(0.6f), bodyTop + dp(1.1f), locoLeft + cabW - dp(0.3f), bodyTop + dp(1.1f), strokePaint);
                    // Angled panoramic cyan windshield + white glint
                    float wsL = locoLeft + cabW - dp(2.7f);
                    float wsR = locoLeft + cabW + dp(1.2f);
                    float wsT = bodyTop + dp(1.4f);
                    float wsB = hoodTop + dp(1.85f);
                    drawTri(c, wsL, wsT, wsR, wsB, wsL, wsB, withAlpha(c2, 0.96f));
                    drawTri(c, wsL, wsT, wsL + dp(2.0f), wsT, wsR, wsB, withAlpha(c2, 0.96f));
                    strokePaint.setColor(rgba(255, 255, 255, 0.82f));
                    c.drawLine(wsL + dp(0.4f), wsT + dp(0.25f), wsL + dp(1.6f), wsT + dp(0.25f), strokePaint);
                } else {
                    fillPaint.setShader(null);
                }

                // Aerodynamic ivory-gold nose cone + crimson stripe + golden cowcatcher
                drawTri(c, locoRight - dp(0.9f), hoodTop + dp(0.2f), noseTipX, railTopY - dp(1.8f), locoRight - dp(0.9f), railTopY - dp(0.7f), ivoryCream);
                strokePaint.setStrokeWidth(dp(0.6f));
                strokePaint.setColor(withAlpha(c1, 0.90f));
                c.drawLine(locoLeft + dp(0.6f), hoodTop + dp(0.3f), locoRight - dp(0.3f), hoodTop + dp(0.3f), strokePaint);
                fillPaint.setColor(crimson);
                c.drawRect(locoLeft + dp(0.5f), railTopY - dp(2.75f), locoRight - dp(0.2f), railTopY - dp(1.75f), fillPaint);
                drawTri(c, locoRight - dp(0.6f), railTopY - dp(1.85f), noseTipX + dp(0.6f), railTopY - dp(0.4f), locoRight - dp(0.6f), railTopY - dp(0.4f), withAlpha(c1, 0.96f));

                // Chimney funnel + animated spark
                float fx = Math.max(locoLeft + dp(2.3f), locoRight - dp(1.8f));
                fillPaint.setColor(withAlpha(c1, 0.90f));
                c.drawRect(fx - dp(0.75f), hoodTop - dp(0.95f), fx + dp(0.75f), hoodTop + dp(0.15f), fillPaint);
                float spY = hoodTop - dp(2.05f) - (media.playing ? ((float) Math.sin(tSec * 6.0f) * dp(0.4f)) : 0f);
                fillPaint.setColor(withAlpha(c1, 0.96f * shimmer));
                c.drawCircle(fx, spY, dp(0.95f), fillPaint);
                fillPaint.setColor(withAlpha(c2, 0.65f * shimmer));
                c.drawCircle(fx - dp(2.4f), spY - dp(0.7f), dp(0.58f), fillPaint);

                // Double bogies on locomotive
                if (bodyW >= dp(10.5f)) {
                    for (float bx : new float[]{locoLeft + dp(1.6f), locoRight - dp(4.7f)}) {
                        fillPaint.setColor(bogieDark);
                        c.drawRect(bx, railTopY - dp(0.9f), bx + dp(3.3f), railTopY - dp(0.1f), fillPaint);
                        fillPaint.setColor(withAlpha(c1, 0.96f));
                        c.drawCircle(bx + dp(0.75f), railTopY - dp(0.1f), dp(0.68f), fillPaint);
                        c.drawCircle(bx + dp(2.55f), railTopY - dp(0.1f), dp(0.68f), fillPaint);
                    }
                } else {
                    fillPaint.setColor(withAlpha(c1, 0.96f));
                    c.drawCircle(locoLeft + dp(2.1f), railTopY - dp(0.1f), dp(0.72f), fillPaint);
                    c.drawCircle(locoRight - dp(1.8f), railTopY - dp(0.1f), dp(0.72f), fillPaint);
                }
                break;
            }
            case DISCORD_BAR: {
                float railH = dp(3.2f);
                tmpRect.set(rProgress.left, rcy - railH * 0.5f, rProgress.right, rcy + railH * 0.5f);
                c.drawRoundRect(tmpRect, railH * 0.5f, railH * 0.5f, fillPaintWith(th.railBg));
                if (ratio > 0.002f) {
                    float fw = Math.max(railH, rProgress.width() * ratio);
                    tmpRect.set(rProgress.left, rcy - railH * 0.5f, rProgress.left + fw, rcy + railH * 0.5f);
                    c.drawRoundRect(tmpRect, railH * 0.5f, railH * 0.5f, fillPaintWith(withAlpha(c1, 0.98f)));
                }
                float txDot = rProgress.left + rProgress.width() * ratio;
                fillPaint.setColor(Color.WHITE);
                c.drawCircle(txDot, rcy, dp(3.6f), fillPaint);
                break;
            }
            case XP_BAR: {
                float railH = dp(4.8f);
                tmpRect.set(rProgress.left, rcy - railH * 0.5f, rProgress.right, rcy + railH * 0.5f);
                fillPaint.setShader(null);
                fillPaint.setColor(rgba(19, 34, 16, 0.95f));
                c.drawRect(tmpRect, fillPaint);
                if (ratio > 0.002f) {
                    float fw = Math.max(dp(1.5f), rProgress.width() * ratio);
                    fillPaint.setColor(withAlpha(c1, 0.98f));
                    c.drawRect(tmpRect.left, tmpRect.top, tmpRect.left + fw, tmpRect.bottom, fillPaint);
                    fillPaint.setColor(rgba(184, 255, 107, 0.72f));
                    c.drawRect(tmpRect.left, tmpRect.top, tmpRect.left + fw, tmpRect.top + dp(1.4f), fillPaint);
                    fillPaint.setColor(rgba(77, 168, 23, 0.85f));
                    c.drawRect(tmpRect.left, tmpRect.bottom - dp(1.2f), tmpRect.left + fw, tmpRect.bottom, fillPaint);
                }
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.8f));
                strokePaint.setColor(rgba(0, 0, 0, 0.82f));
                for (int i = 1; i < 16; i++) {
                    float tkx = tmpRect.left + rProgress.width() * (i / 16f);
                    c.drawLine(tkx, tmpRect.top, tkx, tmpRect.bottom, strokePaint);
                }
                strokePaint.setColor(rgba(0, 0, 0, 0.96f));
                c.drawRect(tmpRect, strokePaint);
                // Pixel XP Orb square at progress tip
                float txOrb = rProgress.left + rProgress.width() * ratio;
                float hs = dp(2.0f);
                fillPaint.setColor(withAlpha(c1, 1f));
                c.drawRect(txOrb - hs, rcy - hs, txOrb + hs, rcy + hs, fillPaint);
                fillPaint.setColor(rgba(255, 255, 214, 0.96f));
                c.drawRect(txOrb - dp(1.1f), rcy - dp(1.1f), txOrb + dp(0.3f), rcy + dp(0.3f), fillPaint);
                strokePaint.setColor(rgba(0, 0, 0, 0.95f));
                c.drawRect(txOrb - hs, rcy - hs, txOrb + hs, rcy + hs, strokePaint);
                break;
            }
            case ARMOR_PLATES: {
                float railH = dp(4.0f);
                float gap = dp(3.0f);
                float segW = (rProgress.width() - gap * 2f) / 3f;
                for (int i = 0; i < 3; i++) {
                    float sx = rProgress.left + i * (segW + gap);
                    tmpRect.set(sx, rcy - railH * 0.5f, sx + segW, rcy + railH * 0.5f);
                    c.drawRoundRect(tmpRect, dp(1.2f), dp(1.2f), fillPaintWith(th.railBg));
                    float segFrac = clamp01(ratio * 3f - i);
                    if (segFrac > 0.005f) {
                        tmpRect.set(sx, rcy - railH * 0.5f, sx + segW * segFrac, rcy + railH * 0.5f);
                        c.drawRoundRect(tmpRect, dp(1.2f), dp(1.2f), fillPaintWith(withAlpha(c1, 0.98f)));
                    }
                }
                float txDot = rProgress.left + rProgress.width() * ratio;
                fillPaint.setColor(withAlpha(c2, 0.98f));
                c.drawRect(txDot - dp(1.0f), rcy - dp(4.0f), txDot + dp(1.0f), rcy + dp(4.0f), fillPaint);
                break;
            }
            case MOOD_BAR: {
                float railH = dp(4.8f);
                tmpRect.set(rProgress.left, rcy - railH * 0.5f, rProgress.right, rcy + railH * 0.5f);
                c.drawRoundRect(tmpRect, railH * 0.5f, railH * 0.5f, fillPaintWith(th.railBg));
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.75f));
                strokePaint.setColor(withAlpha(c2, 0.28f));
                c.drawRoundRect(tmpRect, railH * 0.5f, railH * 0.5f, strokePaint);
                if (ratio > 0.002f) {
                    float fw = Math.max(railH, rProgress.width() * ratio);
                    tmpRect.set(rProgress.left, rcy - railH * 0.5f, rProgress.left + fw, rcy + railH * 0.5f);
                    int startCol = rgba(115, 242, 87, 0.98f);
                    int endCol = withAlpha(c1, 0.99f);
                    if (cachedProgShader == null || Math.abs(fw - cachedProgW) > 1.0f
                            || startCol != cachedProgStart || endCol != cachedProgEnd) {
                        cachedProgW = fw;
                        cachedProgStart = startCol;
                        cachedProgEnd = endCol;
                        cachedProgShader = new LinearGradient(
                                tmpRect.left, 0f, tmpRect.right, 0f,
                                startCol, endCol, Shader.TileMode.CLAMP
                        );
                    }
                    fillPaint.setShader(cachedProgShader);
                    c.drawRoundRect(tmpRect, railH * 0.5f, railH * 0.5f, fillPaint);
                    fillPaint.setShader(null);
                    tmpRect.set(rProgress.left + dp(1.2f), rcy - railH * 0.36f, rProgress.left + fw - dp(1.2f), rcy - railH * 0.04f);
                    if (tmpRect.right > tmpRect.left) {
                        c.drawRoundRect(tmpRect, dp(1f), dp(1f), fillPaintWith(rgba(255, 255, 255, 0.40f)));
                    }
                }
                strokePaint.setStrokeWidth(dp(0.75f));
                strokePaint.setColor(rgba(255, 255, 255, 0.56f));
                for (int qi = 1; qi < 4; qi++) {
                    float qx = rProgress.left + rProgress.width() * (qi * 0.25f);
                    c.drawLine(qx, rcy - railH * 0.38f, qx, rcy + railH * 0.38f, strokePaint);
                }
                float txDot = rProgress.left + rProgress.width() * ratio;
                float dh = dp(5.2f), dw = dh * 0.58f;
                drawTri(c, txDot, rcy - dh, txDot - dw, rcy, txDot, rcy + dh, rgba(92, 242, 97, 1f));
                drawTri(c, txDot, rcy - dh, txDot, rcy + dh, txDot + dw, rcy, rgba(20, 158, 51, 1f));
                strokePaint.setColor(rgba(255, 255, 255, 0.85f));
                c.drawLine(txDot, rcy - dh, txDot - dw, rcy, strokePaint);
                break;
            }
            case MANA_BAR: {
                // MLBB 5-Tier Mythic / Kill-Streak Progress Bar (Royal Violet -> Crimson-Magenta -> Blazing Gold)
                float railH = dp(4.4f);
                float hy = rcy - dp(0.6f);
                tmpRect.set(rProgress.left, hy - railH * 0.5f, rProgress.right, hy + railH * 0.5f);
                c.drawRoundRect(tmpRect, dp(1.8f), dp(1.8f), fillPaintWith(th.railBg));
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.75f));
                strokePaint.setColor(withAlpha(c1, 0.54f));
                c.drawRoundRect(tmpRect, dp(1.8f), dp(1.8f), strokePaint);
                if (ratio > 0.002f) {
                    float fw = Math.max(dp(3.5f), rProgress.width() * ratio);
                    tmpRect.set(rProgress.left, hy - railH * 0.5f, rProgress.left + fw, hy + railH * 0.5f);
                    int startCol = rgba(139, 61, 255, 0.98f);
                    int endCol = withAlpha(c1, 0.99f);
                    if (cachedProgShader == null || Math.abs(fw - cachedProgW) > 1.0f
                            || startCol != cachedProgStart || endCol != cachedProgEnd) {
                        cachedProgW = fw;
                        cachedProgStart = startCol;
                        cachedProgEnd = endCol;
                        cachedProgShader = new LinearGradient(
                                tmpRect.left, 0f, tmpRect.right, 0f,
                                new int[]{startCol, withAlpha(c2, 0.98f), endCol},
                                new float[]{0f, 0.54f, 1f}, Shader.TileMode.CLAMP
                        );
                    }
                    fillPaint.setShader(cachedProgShader);
                    c.drawRoundRect(tmpRect, dp(1.6f), dp(1.6f), fillPaint);
                    fillPaint.setShader(null);
                    tmpRect.set(rProgress.left + dp(1f), hy - railH * 0.36f, rProgress.left + fw - dp(1f), hy - railH * 0.05f);
                    if (tmpRect.right > tmpRect.left) {
                        c.drawRoundRect(tmpRect, dp(0.7f), dp(0.7f), fillPaintWith(rgba(255, 245, 219, 0.36f)));
                    }
                }
                strokePaint.setStrokeWidth(dp(0.7f));
                strokePaint.setColor(rgba(255, 217, 115, 0.55f));
                for (int si = 1; si < 5; si++) {
                    float sx = rProgress.left + rProgress.width() * (si * 0.20f);
                    c.drawLine(sx, hy - railH * 0.40f, sx, hy + railH * 0.40f, strokePaint);
                }
                // Thin blazing gold rank-glow underline
                strokePaint.setStrokeWidth(dp(0.85f));
                strokePaint.setColor(withAlpha(c1, 0.62f));
                c.drawLine(rProgress.left + dp(0.8f), hy + railH * 0.5f + dp(1.4f),
                        rProgress.left + rProgress.width() * Math.max(0.08f, ratio), hy + railH * 0.5f + dp(1.4f), strokePaint);
                // Winged Mythical Glory crest cursor
                float txDot = rProgress.left + rProgress.width() * ratio;
                float dh = dp(5.4f), dw = dh * 0.64f;
                int goldThumb = withAlpha(c1, 1f);
                drawTri(c, txDot - dw - dp(2.2f), hy - dp(0.4f), txDot - dw + dp(0.2f), hy - dp(1.6f), txDot - dw + dp(0.2f), hy + dp(1.3f), goldThumb);
                drawTri(c, txDot + dw + dp(2.2f), hy - dp(0.4f), txDot + dw - dp(0.2f), hy - dp(1.6f), txDot + dw - dp(0.2f), hy + dp(1.3f), goldThumb);
                drawTri(c, txDot, hy - dh, txDot - dw, hy, txDot, hy + dh, goldThumb);
                drawTri(c, txDot, hy - dh, txDot, hy + dh, txDot + dw, hy, goldThumb);
                float idh = dh * 0.54f, idw = dw * 0.54f;
                int magThumb = withAlpha(c2, 0.98f);
                drawTri(c, txDot, hy - idh, txDot - idw, hy, txDot, hy + idh, magThumb);
                drawTri(c, txDot, hy - idh, txDot, hy + idh, txDot + idw, hy, magThumb);
                strokePaint.setColor(rgba(255, 245, 214, 0.92f));
                c.drawLine(txDot, hy - dh, txDot - dw, hy, strokePaint);
                break;
            }
            default: { // SMOOTH_GRADIENT / THICK_PILL
                float railH = (th.progress == AppTheme.ProgressStyle.THICK_PILL) ? dp(5.2f) : dp(3.5f);
                tmpRect.set(rProgress.left, rcy - railH * 0.5f, rProgress.right, rcy + railH * 0.5f);
                c.drawRoundRect(tmpRect, railH * 0.5f, railH * 0.5f, fillPaintWith(th.railBg));
                if (ratio > 0.002f) {
                    float fw = Math.max(railH, rProgress.width() * ratio);
                    tmpRect.set(rProgress.left, rcy - railH * 0.5f, rProgress.left + fw, rcy + railH * 0.5f);
                    int startCol = (th.progress == AppTheme.ProgressStyle.THICK_PILL)
                            ? withAlpha(c2, 0.94f)
                            : rgba(255, 255, 255, 0.92f);
                    int endCol = withAlpha(c1, 0.98f);
                    if (cachedProgShader == null || Math.abs(fw - cachedProgW) > 1.0f
                            || startCol != cachedProgStart || endCol != cachedProgEnd) {
                        cachedProgW = fw;
                        cachedProgStart = startCol;
                        cachedProgEnd = endCol;
                        cachedProgShader = new LinearGradient(
                                tmpRect.left, 0f, tmpRect.right, 0f,
                                startCol, endCol, Shader.TileMode.CLAMP
                        );
                    }
                    fillPaint.setShader(cachedProgShader);
                    c.drawRoundRect(tmpRect, railH * 0.5f, railH * 0.5f, fillPaint);
                    fillPaint.setShader(null);
                }
                break;
            }
        }

        textPaint.setTypeface(tfRegular(th));
        textPaint.setTextSize(textDp(th, 8.2f));
        textPaint.setColor(th.textMuted);
        textPaint.setTextAlign(Paint.Align.LEFT);
        c.drawText(formatTime(pos), rProgress.left, dp(70.5f), textPaint);
        textPaint.setTextAlign(Paint.Align.RIGHT);
        c.drawText(formatTime(dur), rProgress.right, dp(70.5f), textPaint);

        // Controls row (exact vertical center cy = dp(91f), symmetric 6dp margins inside dock [6..w-6])
        if (media.connected) {
            rPrev.set(dp(12f), dp(79.5f), dp(35f), dp(102.5f));
            rPlay.set(dp(40f), dp(77.5f), dp(67f), dp(104.5f));
            rNext.set(dp(72f), dp(79.5f), dp(95f), dp(102.5f));
            drawMiniCircleBtn(c, rPrev, false, th, "PREV");
            drawMiniCircleBtn(c, rPlay, true, th, media.playing ? "PAUSE" : "PLAY");
            drawMiniCircleBtn(c, rNext, false, th, "NEXT");
        } else {
            rOpenSpotify.set(dp(12f), dp(80f), dp(96f), dp(102f));
            fillPaint.setShader(null);
            fillPaint.setColor(withAlpha(c1, 0.36f));
            c.drawRoundRect(rOpenSpotify, dp(th.chipRadiusDp), dp(th.chipRadiusDp), fillPaint);
            strokePaint.setShader(null);
            strokePaint.setStrokeWidth(dp(0.9f));
            strokePaint.setColor(withAlpha(c1, 0.85f));
            c.drawRoundRect(rOpenSpotify, dp(th.chipRadiusDp), dp(th.chipRadiusDp), strokePaint);
            textPaint.setTypeface(tfBold(th));
            textPaint.setTextSize(textDp(th, 9.2f));
            textPaint.setColor(Color.WHITE);
            textPaint.setTextAlign(Paint.Align.CENTER);
            Paint.FontMetrics ofm = textPaint.getFontMetrics();
            c.drawText("Abrir música", rOpenSpotify.centerX(), rOpenSpotify.centerY() - (ofm.ascent + ofm.descent) * 0.5f, textPaint);
        }

        // Volume capsule (STREAM_MUSIC, exact same cy = dp(91f) & 6dp right margin)
        float capLeft = dp(102f);
        float capRight = w - dp(12f);
        float capR = dp(th.capsuleRadiusDp);
        tmpRect.set(capLeft, dp(79.5f), capRight, dp(102.5f));
        fillPaint.setShader(null);
        fillPaint.setColor(th.surfaceBg);
        c.drawRoundRect(tmpRect, capR, capR, fillPaint);
        strokePaint.setShader(null);
        strokePaint.setStrokeWidth(dp(0.8f));
        strokePaint.setColor(th.surfaceBd);
        c.drawRoundRect(tmpRect, capR, capR, strokePaint);

        rMute.set(capLeft + dp(2f), dp(80f), capLeft + dp(22f), dp(102f));
        rVolume.set(capLeft + dp(24f), dp(79.5f), capRight - dp(29f), dp(102.5f));
        int curV = audioManager != null ? audioManager.getStreamVolume(AudioManager.STREAM_MUSIC) : 0;
        int maxV = audioManager != null ? Math.max(1, audioManager.getStreamMaxVolume(AudioManager.STREAM_MUSIC)) : 1;
        float vRatio = clamp01(curV / (float) maxV);

        drawSpeakerIcon(c, rMute.centerX(), rMute.centerY(), curV == 0, th);
        drawSlider(c, rVolume, vRatio, th);

        textPaint.setTypeface(tfRegular(th));
        textPaint.setTextSize(textDp(th, 8.2f));
        textPaint.setColor(th.textSub);
        textPaint.setTextAlign(Paint.Align.RIGHT);
        Paint.FontMetrics vfm = textPaint.getFontMetrics();
        c.drawText(Math.round(vRatio * 100f) + "%", capRight - dp(7f), dp(91f) - (vfm.ascent + vfm.descent) * 0.5f, textPaint);
    }

    private void drawMarqueeText(Canvas c, String text, float left, float right, float clipTop, float clipBottom, float baseY) {
        float availW = Math.max(10f, right - left);
        float textW = textPaint.measureText(text);
        if (textW <= availW) {
            c.drawText(text, left, baseY, textPaint);
            return;
        }
        marqueeNeeded = true;
        ensureTicker();

        float overflow = textW - availW + dp(4f);
        float pauseInit = 1300f;
        float pauseEnd = 1100f;
        float pauseRestart = 10000f;
        float travelMs = Math.max(1600f, (overflow / dp(24f)) * 1000f);
        float totalCycle = pauseInit + travelMs + pauseEnd + travelMs + pauseRestart;
        float elapsed = (SystemClock.elapsedRealtime() - marqueeStartMs) % totalCycle;

        float frac;
        if (elapsed < pauseInit) {
            frac = 0f;
        } else if (elapsed < pauseInit + travelMs) {
            float u = (elapsed - pauseInit) / travelMs;
            frac = u * u * (3f - 2f * u); // smoothstep
            marqueeScrollingNow = true;
        } else if (elapsed < pauseInit + travelMs + pauseEnd) {
            frac = 1f;
        } else if (elapsed < pauseInit + travelMs + pauseEnd + travelMs) {
            float u = (elapsed - pauseInit - travelMs - pauseEnd) / travelMs;
            frac = 1f - (u * u * (3f - 2f * u)); // smoothstep back
            marqueeScrollingNow = true;
        } else {
            frac = 0f; // 10s rest before restarting
        }

        int sc = c.save();
        c.clipRect(left, clipTop, right, clipBottom);
        c.drawText(text, left - overflow * frac, baseY, textPaint);
        c.restoreToCount(sc);
    }

    private Paint fillPaintWith(int color) {
        fillPaint.setShader(null);
        fillPaint.setColor(color);
        return fillPaint;
    }

    private void drawSettings(Canvas c, float w, float h, AppTheme th) {
        // Divider
        strokePaint.setShader(null);
        strokePaint.setStrokeWidth(dp(0.8f));
        strokePaint.setColor(th.divider);
        c.drawLine(dp(10f), dp(115f), w - dp(10f), dp(115f), strokePaint);

        // Cristal opacity slider
        textPaint.setTypeface(tfRegular(th));
        textPaint.setTextSize(textDp(th, 9.2f));
        textPaint.setColor(th.textMain);
        textPaint.setTextAlign(Paint.Align.LEFT);
        c.drawText("Cristal", dp(10f), dp(132f), textPaint);

        rOpacity.set(dp(44f), dp(118f), w - dp(36f), dp(140f));
        float opRatio = clamp01((prefs.opacity - 0.10f) / 0.85f);
        drawSlider(c, rOpacity, opRatio, th);

        textPaint.setTextAlign(Paint.Align.RIGHT);
        textPaint.setColor(th.textSub);
        c.drawText(Math.round(prefs.opacity * 100f) + "%", w - dp(10f), dp(132f), textPaint);

        // 9 Compact chips across 3 rows (3x3)
        String[] labels = new String[]{
                "Pill: " + prefs.pillSizeLabel(),
                "Tinte",
                "Claro",
                "Borde",
                "Fijar pos.",
                "Auto-ocultar",
                "Fantasma",
                "FPS: " + prefs.fpsModeShortLabel(),
                "Ocultar"
        };
        boolean[] active = new boolean[]{
                false,
                prefs.adaptiveTint,
                prefs.themeId == AppTheme.LIQUID_LIGHT,
                prefs.edgeSnapEnabled,
                prefs.lockPosition,
                prefs.autoHideIdle,
                ghostMode,
                prefs.fpsMode != AppPrefs.FPS_ECO,
                false
        };

        float[][] rows = new float[][]{
                {dp(10f), dp(144f), dp(68f), dp(66f), dp(68f)}, // 3 chips
                {dp(10f), dp(167f), dp(68f), dp(66f), dp(68f)}, // 3 chips
                {dp(10f), dp(190f), dp(68f), dp(66f), dp(68f)}  // 3 chips
        };
        int idx = 0;
        float chipH = dp(19f);
        float chipR = dp(th.chipRadiusDp);
        float gap = dp(5f);
        int acc = effAccent1(th);

        for (float[] row : rows) {
            float rx = row[0];
            float ry = row[1];
            for (int j = 2; j < row.length && idx < labels.length; j++, idx++) {
                float cw = row[j];
                rChips[idx].set(rx, ry, rx + cw, ry + chipH);
                boolean isOn = active[idx];

                fillPaint.setShader(null);
                fillPaint.setColor(isOn ? withAlpha(acc, 0.36f) : th.surfaceBg);
                c.drawRoundRect(rChips[idx], chipR, chipR, fillPaint);

                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.85f));
                strokePaint.setColor(isOn ? withAlpha(acc, 0.85f) : th.surfaceBd);
                c.drawRoundRect(rChips[idx], chipR, chipR, strokePaint);

                textPaint.setTypeface(isOn ? tfBold(th) : tfRegular(th));
                textPaint.setTextSize(textDp(th, 8.6f));
                textPaint.setColor(isOn ? Color.WHITE : th.textMain);
                textPaint.setTextAlign(Paint.Align.CENTER);
                Paint.FontMetrics fm = textPaint.getFontMetrics();
                c.drawText(labels[idx], rChips[idx].centerX(), rChips[idx].centerY() - (fm.ascent + fm.descent) * 0.5f, textPaint);

                rx += cw + gap;
            }
        }

        // Theme Selector (3x3 grid)
        textPaint.setTypeface(tfRegular(th));
        textPaint.setTextSize(textDp(th, 8.4f));
        textPaint.setColor(th.textSub);
        textPaint.setTextAlign(Paint.Align.LEFT);
        c.drawText("Tema", dp(10f), dp(220f), textPaint);

        float tW = (w - dp(20f) - dp(9f)) / 4f;
        float tH = dp(17.5f);
        float tGapX = dp(3f);
        float tGapY = dp(3.5f);
        float tStartY = dp(225f);
        for (int i = 0; i < AppTheme.COUNT; i++) {
            AppTheme item = AppTheme.ALL[i];
            int col = i % 4;
            int row = i / 4;
            float tx = dp(10f) + col * (tW + tGapX);
            float ty = tStartY + row * (tH + tGapY);
            rThemes[i].set(tx, ty, tx + tW, ty + tH);

            boolean isSel = (prefs.themeId == item.id);
            fillPaint.setShader(null);
            fillPaint.setColor(isSel ? withAlpha(item.accent1, 0.34f) : th.surfaceBg);
            c.drawRoundRect(rThemes[i], chipR, chipR, fillPaint);

            strokePaint.setShader(null);
            strokePaint.setStrokeWidth(dp(isSel ? 1.15f : 0.8f));
            strokePaint.setColor(isSel ? withAlpha(item.accent1, 0.92f) : th.surfaceBd);
            c.drawRoundRect(rThemes[i], chipR, chipR, strokePaint);

            // Swatch dot
            float dotX = tx + dp(5.5f);
            float dotY = rThemes[i].centerY();
            fillPaint.setColor(item.accent1);
            c.drawCircle(dotX, dotY, dp(2.3f), fillPaint);
            strokePaint.setStrokeWidth(dp(0.55f));
            strokePaint.setColor(rgba(255, 255, 255, item.isLight ? 0.85f : 0.45f));
            c.drawCircle(dotX, dotY, dp(2.3f), strokePaint);

            textPaint.setTypeface(isSel ? tfBold(th) : tfRegular(th));
            textPaint.setTextSize(textDp(th, 6.9f));
            textPaint.setColor((isSel && !item.isLight) ? Color.WHITE : th.textMain);
            textPaint.setTextAlign(Paint.Align.LEFT);
            Paint.FontMetrics fm = textPaint.getFontMetrics();
            c.drawText(item.label, dotX + dp(4.5f), dotY - (fm.ascent + fm.descent) * 0.5f, textPaint);
        }

        // Watermark — visible ONLY when Settings drawer is open
        textPaint.setTypeface(tfRegular(th));
        textPaint.setTextSize(textDp(th, 7.6f));
        textPaint.setColor(th.wmCol);
        textPaint.setTextAlign(Paint.Align.RIGHT);
        c.drawText("Frost_343 · v1.1.0", w - dp(10f), h - dp(4.5f), textPaint);
    }

    private void drawToast(Canvas c, float w, float h, AppTheme th) {
        long age = SystemClock.elapsedRealtime() - toastStartMs;
        float alpha = age < 120L ? age / 120f : (age > 920L ? clamp01((1200f - age) / 280f) : 1f);
        float ease = alpha * alpha * (3f - 2f * alpha);
        float dy = (1f - ease) * dp(4f);
        boolean isVol = toastText.startsWith("Vol ") || "Silencio".equals(toastText);

        textPaint.setTypeface(tfBold(th));
        textPaint.setTextSize(textDp(th, 8.6f));
        float thPx = isVol ? dp(19f) : dp(16.5f);
        float tw = Math.min(w - dp(12f), Math.max(dp(48f), textPaint.measureText(toastText) + dp(22f)));
        float x = (w - tw) * 0.5f;
        float y = (mode == Mode.PILL) ? ((h - thPx) * 0.5f + dy * 0.4f) : (dp(56f) + dy);
        float rad = Math.min(dp(th.chipRadiusDp), thPx * 0.5f);
        int c1 = effAccent1(th);

        // Soft drop shadow
        tmpRect.set(x - dp(1.2f), y + dp(1.2f), x + tw + dp(1.2f), y + thPx + dp(1.2f));
        fillPaint.setShader(null);
        fillPaint.setColor(rgba(0, 0, 0, 0.40f * alpha));
        c.drawRoundRect(tmpRect, rad + dp(0.8f), rad + dp(0.8f), fillPaint);

        // High-opacity themed background + subtle accent wash
        tmpRect.set(x, y, x + tw, y + thPx);
        fillPaint.setColor(withAlpha(th.toastBg, 0.95f * alpha));
        c.drawRoundRect(tmpRect, rad, rad, fillPaint);
        fillPaint.setColor(withAlpha(c1, 0.14f * alpha));
        c.drawRoundRect(tmpRect, rad, rad, fillPaint);

        // Accent-tinted crisp border
        strokePaint.setShader(null);
        strokePaint.setStrokeWidth(dp(0.95f));
        strokePaint.setColor(withAlpha(c1, 0.75f * alpha));
        c.drawRoundRect(tmpRect, rad, rad, strokePaint);

        // Leading status accent indicator
        float dotCy = isVol ? (y + (thPx - dp(3f)) * 0.5f) : (y + thPx * 0.5f);
        if (th.bg == AppTheme.BgStyle.CYBER_HUD) {
            fillPaint.setColor(withAlpha(c1, 0.98f * alpha));
            c.drawRect(x + dp(6f), dotCy - dp(3.2f), x + dp(7.8f), dotCy + dp(3.2f), fillPaint);
        } else {
            fillPaint.setColor(withAlpha(c1, 0.28f * alpha));
            c.drawCircle(x + dp(7.5f), dotCy, dp(3.6f), fillPaint);
            fillPaint.setColor(withAlpha(c1, 0.98f * alpha));
            c.drawCircle(x + dp(7.5f), dotCy, dp(1.9f), fillPaint);
        }

        // Live mini volume meter bar for volume/mute toasts
        if (isVol && audioManager != null) {
            int curV = audioManager.getStreamVolume(AudioManager.STREAM_MUSIC);
            int maxV = Math.max(1, audioManager.getStreamMaxVolume(AudioManager.STREAM_MUSIC));
            float vRatio = clamp01(curV / (float) maxV);
            float barL = x + dp(7f);
            float barR = x + tw - dp(7f);
            float barT = y + thPx - dp(3.5f);
            float barH = dp(1.8f);
            tmpRect.set(barL, barT, barR, barT + barH);
            fillPaint.setColor(rgba(255, 255, 255, 0.16f * alpha));
            c.drawRoundRect(tmpRect, barH * 0.5f, barH * 0.5f, fillPaint);
            if (vRatio > 0.005f) {
                float fw = Math.max(barH, (barR - barL) * vRatio);
                tmpRect.set(barL, barT, barL + fw, barT + barH);
                fillPaint.setColor(withAlpha(c1, 0.96f * alpha));
                c.drawRoundRect(tmpRect, barH * 0.5f, barH * 0.5f, fillPaint);
            }
        }

        textPaint.setColor(rgba(255, 255, 255, 0.98f * alpha));
        textPaint.setTextAlign(Paint.Align.CENTER);
        Paint.FontMetrics fm = textPaint.getFontMetrics();
        float textLeft = x + dp(12f);
        float textRight = x + tw - dp(5f);
        float textCy = isVol ? (y + (thPx - dp(3f)) * 0.5f) : (y + thPx * 0.5f);
        c.drawText(toastText, (textLeft + textRight) * 0.5f, textCy - (fm.ascent + fm.descent) * 0.5f, textPaint);
    }

    private void drawSlider(Canvas c, RectF hit, float ratio, AppTheme th) {
        float railH = dp(3.0f);
        float cy = hit.centerY();
        tmpRect.set(hit.left, cy - railH * 0.5f, hit.right, cy + railH * 0.5f);
        fillPaint.setShader(null);
        fillPaint.setColor(th.railBg);
        c.drawRoundRect(tmpRect, railH * 0.5f, railH * 0.5f, fillPaint);

        if (ratio > 0.004f) {
            tmpRect.set(hit.left, cy - railH * 0.5f, hit.left + Math.max(railH, hit.width() * ratio), cy + railH * 0.5f);
            fillPaint.setColor(th.railFg);
            c.drawRoundRect(tmpRect, railH * 0.5f, railH * 0.5f, fillPaint);
        }

        fillPaint.setColor(th.thumb);
        c.drawCircle(hit.left + hit.width() * ratio, cy, dp(4.5f), fillPaint);
    }

    private void drawMiniCircleBtn(Canvas c, RectF rect, boolean active, AppTheme th, String kind) {
        float cx = rect.centerX();
        float cy = rect.centerY();
        int matchHit = HIT_NONE;
        if ("G".equals(kind)) matchHit = HIT_GHOST;
        else if ("S".equals(kind)) matchHit = HIT_SETTINGS;
        else if ("PREV".equals(kind)) matchHit = HIT_PREV;
        else if ("PLAY".equals(kind) || "PAUSE".equals(kind)) matchHit = HIT_PLAY;
        else if ("NEXT".equals(kind)) matchHit = HIT_NEXT;
        float sc = (matchHit != HIT_NONE && pressedHit == matchHit)
                ? Math.max(0.84f, Math.min(1.08f, pressSpring.val))
                : 1f;
        int btnSave = -1;
        if (Math.abs(sc - 1f) > 0.005f) {
            btnSave = c.save();
            c.scale(sc, sc, cx, cy);
        }
        float r = rect.width() * 0.5f;
        boolean isPlay = r > dp(12f);
        int acc = effAccent1(th);

        int bg;
        int bd;
        int fg;
        float sw = dp(0.85f);

        if (th.button == AppTheme.ButtonStyle.SPOTIFY_SOLID && isPlay) {
            bg = withAlpha(acc, 0.98f);
            bd = acc;
            fg = Color.rgb(10, 20, 14);
        } else if (th.button == AppTheme.ButtonStyle.HYPER_PILL && isPlay) {
            bg = withAlpha(acc, 0.96f);
            bd = rgba(255, 210, 166, 0.55f);
            fg = Color.WHITE;
        } else if (th.button == AppTheme.ButtonStyle.TACTILE_KEY) {
            bg = (active && !isPlay) ? withAlpha(acc, 0.40f) : th.surfaceBg;
            bd = active ? withAlpha(acc, 0.90f) : th.surfaceBd;
            fg = th.textMain;
            sw = dp(1.0f);
        } else if (th.button == AppTheme.ButtonStyle.MINIMAL_GHOST) {
            bg = (active && !isPlay) ? withAlpha(acc, 0.26f) : Color.TRANSPARENT;
            bd = (isPlay || active) ? rgba(255, 255, 255, 0.45f) : Color.TRANSPARENT;
            fg = th.textMain;
        } else if (th.button == AppTheme.ButtonStyle.WA_CIRCLE) {
            if (isPlay) {
                bg = withAlpha(acc, 0.96f);
                bd = acc;
                fg = Color.rgb(11, 20, 26);
                sw = dp(0.9f);
            } else {
                bg = active ? withAlpha(acc, 0.36f) : th.surfaceBg;
                bd = active ? withAlpha(acc, 0.85f) : th.surfaceBd;
                fg = th.textMain;
                sw = dp(0.85f);
            }
        } else if (th.button == AppTheme.ButtonStyle.YT_PLAYER) {
            if (isPlay) {
                bg = rgba(255, 255, 255, 0.97f);
                bd = Color.WHITE;
                fg = Color.rgb(15, 15, 18);
                sw = dp(0.9f);
            } else {
                bg = active ? withAlpha(acc, 0.34f) : th.surfaceBg;
                bd = active ? withAlpha(acc, 0.85f) : th.surfaceBd;
                fg = Color.WHITE;
                sw = dp(0.85f);
            }
        } else if (th.button == AppTheme.ButtonStyle.FILIGREE_MEDALLION) {
            int c2 = effAccent2(th);
            if (isPlay) {
                bg = rgba(219, 230, 245, 0.96f);
                bd = withAlpha(c2, 0.95f);
                fg = Color.rgb(15, 20, 31);
                sw = dp(1.1f);
            } else {
                bg = active ? withAlpha(c2, 0.32f) : th.surfaceBg;
                bd = active ? withAlpha(c2, 0.90f) : th.surfaceBd;
                fg = th.textMain;
                sw = dp(0.9f);
            }
        } else if (th.button == AppTheme.ButtonStyle.ZZZ_CHUNKY) {
            int c2 = effAccent2(th);
            if (isPlay) {
                bg = withAlpha(acc, 0.98f);
                bd = acc;
                fg = Color.rgb(15, 15, 18);
                sw = dp(1.2f);
            } else {
                bg = active ? withAlpha(c2, 0.36f) : th.surfaceBg;
                bd = active ? withAlpha(c2, 0.95f) : withAlpha(acc, 0.58f);
                fg = Color.WHITE;
                sw = dp(1.0f);
            }
        } else if (th.button == AppTheme.ButtonStyle.ASTRAL_GOLD) {
            if (isPlay) {
                bg = withAlpha(acc, 0.96f);
                bd = rgba(255, 245, 209, 0.95f);
                fg = Color.rgb(13, 18, 38);
                sw = dp(1.05f);
            } else {
                bg = active ? withAlpha(acc, 0.30f) : th.surfaceBg;
                bd = withAlpha(acc, active ? 0.92f : 0.46f);
                fg = th.textMain;
                sw = dp(0.9f);
            }
        } else if (th.button == AppTheme.ButtonStyle.DISCORD_FLAT) {
            if (isPlay) {
                bg = withAlpha(acc, 0.97f);
                bd = acc;
                fg = Color.WHITE;
                sw = dp(0.8f);
            } else {
                bg = active ? withAlpha(acc, 0.42f) : Color.rgb(56, 58, 64);
                bd = active ? withAlpha(acc, 0.90f) : rgba(255, 255, 255, 0.10f);
                fg = Color.WHITE;
                sw = dp(0.8f);
            }
        } else if (th.button == AppTheme.ButtonStyle.STONE_BLOCK) {
            int c2 = effAccent2(th);
            if (isPlay) {
                bg = Color.rgb(60, 133, 39);
                bd = Color.rgb(12, 12, 12);
                fg = Color.WHITE;
                sw = dp(1.1f);
            } else {
                bg = active ? withAlpha(c2, 0.44f) : th.surfaceBg;
                bd = Color.rgb(12, 12, 12);
                fg = Color.WHITE;
                sw = dp(1.0f);
            }
        } else if (th.button == AppTheme.ButtonStyle.TAC_SWITCH) {
            if (isPlay) {
                bg = withAlpha(acc, 0.96f);
                bd = acc;
                fg = Color.rgb(20, 26, 23);
                sw = dp(1.0f);
            } else {
                bg = active ? withAlpha(acc, 0.32f) : th.surfaceBg;
                bd = active ? withAlpha(acc, 0.95f) : th.surfaceBd;
                fg = Color.WHITE;
                sw = dp(0.9f);
            }
        } else if (th.button == AppTheme.ButtonStyle.LIFE_BUBBLE) {
            if (isPlay) {
                bg = withAlpha(acc, 0.96f);
                bd = rgba(255, 255, 255, 0.90f);
                fg = Color.WHITE;
                sw = dp(1.1f);
            } else {
                bg = active ? withAlpha(acc, 0.26f) : rgba(255, 255, 255, 0.80f);
                bd = active ? withAlpha(acc, 0.88f) : withAlpha(effAccent2(th), 0.38f);
                fg = th.textMain;
                sw = dp(0.95f);
            }
        } else if (th.button == AppTheme.ButtonStyle.SKILL_HEX) {
            if (isPlay) {
                bg = withAlpha(acc, 0.96f);
                bd = rgba(255, 242, 199, 0.96f);
                fg = rgba(13, 20, 46, 0.98f);
                sw = dp(1.25f);
            } else {
                bg = active ? withAlpha(acc, 0.32f) : rgba(28, 20, 51, 0.86f);
                bd = active ? withAlpha(acc, 0.96f) : withAlpha(acc, 0.52f);
                fg = rgba(250, 245, 230, 0.98f);
                sw = dp(0.95f);
            }
        } else if (th.button == AppTheme.ButtonStyle.AERO_ORB) {
            int c2 = effAccent2(th);
            if (isPlay) {
                bg = withAlpha(c2, 0.88f);
                bd = rgba(255, 255, 255, 0.88f);
                fg = Color.WHITE;
                sw = dp(1.1f);
            } else {
                bg = active ? withAlpha(acc, 0.45f) : th.surfaceBg;
                bd = rgba(255, 255, 255, 0.68f);
                fg = th.textMain;
                sw = dp(0.95f);
            }
        } else if (th.button == AppTheme.ButtonStyle.CYBER_SQUARE) {
            bg = active ? withAlpha(acc, 0.30f) : th.surfaceBg;
            bd = (active || isPlay) ? withAlpha(acc, 0.90f) : th.surfaceBd;
            fg = th.textMain;
            sw = dp(1.1f);
        } else if (th.button == AppTheme.ButtonStyle.SOFT_PILL) {
            bg = active ? withAlpha(acc, 0.34f) : th.surfaceBg;
            bd = active ? withAlpha(acc, 0.88f) : th.surfaceBd;
            fg = th.textMain;
            sw = dp(1.15f);
        } else {
            if (active && isPlay) {
                bg = rgba(255, 255, 255, 0.20f);
            } else if (active) {
                bg = withAlpha(acc, 0.36f);
            } else {
                bg = th.surfaceBg;
            }
            bd = (active && !isPlay) ? withAlpha(acc, 0.85f) : th.surfaceBd;
            fg = (active && !isPlay) ? Color.WHITE : th.textMain;
        }

        fillPaint.setShader(null);
        strokePaint.setShader(null);
        strokePaint.setStrokeWidth(sw);

        if (th.button == AppTheme.ButtonStyle.ROUNDED_SQUARE
                || th.button == AppTheme.ButtonStyle.CYBER_SQUARE
                || th.button == AppTheme.ButtonStyle.HYPER_PILL
                || th.button == AppTheme.ButtonStyle.TACTILE_KEY
                || th.button == AppTheme.ButtonStyle.ZZZ_CHUNKY
                || th.button == AppTheme.ButtonStyle.DISCORD_FLAT
                || th.button == AppTheme.ButtonStyle.STONE_BLOCK
                || th.button == AppTheme.ButtonStyle.TAC_SWITCH) {
            float br;
            if (th.button == AppTheme.ButtonStyle.CYBER_SQUARE || th.button == AppTheme.ButtonStyle.TACTILE_KEY) {
                br = dp(3.2f);
            } else if (th.button == AppTheme.ButtonStyle.HYPER_PILL) {
                br = isPlay ? dp(10.5f) : dp(7.5f);
            } else if (th.button == AppTheme.ButtonStyle.ZZZ_CHUNKY || th.button == AppTheme.ButtonStyle.DISCORD_FLAT) {
                br = dp(6f);
            } else if (th.button == AppTheme.ButtonStyle.TAC_SWITCH) {
                br = dp(2.4f);
            } else if (th.button == AppTheme.ButtonStyle.STONE_BLOCK) {
                br = dp(0.9f);
            } else {
                br = dp(5.5f);
            }
            if (th.button == AppTheme.ButtonStyle.ZZZ_CHUNKY) {
                // Comic hard-shadow offset
                tmpRect.set(rect.left + dp(1.5f), rect.top + dp(1.5f), rect.right + dp(1.5f), rect.bottom + dp(1.5f));
                fillPaint.setColor(rgba(0, 0, 0, 0.72f));
                c.drawRoundRect(tmpRect, br, br, fillPaint);
            }
            if (Color.alpha(bg) > 0) {
                fillPaint.setColor(bg);
                c.drawRoundRect(rect, br, br, fillPaint);
            }
            if (Color.alpha(bd) > 0) {
                strokePaint.setColor(bd);
                c.drawRoundRect(rect, br, br, strokePaint);
            }
            if (th.button == AppTheme.ButtonStyle.ZZZ_CHUNKY && isPlay) {
                strokePaint.setStrokeWidth(dp(0.95f));
                strokePaint.setColor(rgba(255, 255, 255, 0.48f));
                c.drawLine(rect.left + dp(4.5f), rect.top + dp(1.4f), rect.right - dp(4.5f), rect.top + dp(1.4f), strokePaint);
            }
            if (th.button == AppTheme.ButtonStyle.STONE_BLOCK) {
                if (isPlay) {
                    strokePaint.setStrokeWidth(dp(1.3f));
                    strokePaint.setColor(rgba(115, 209, 77, 0.85f));
                    c.drawLine(rect.left + dp(1.2f), rect.top + dp(1.2f), rect.right - dp(1.2f), rect.top + dp(1.2f), strokePaint);
                    c.drawLine(rect.left + dp(1.2f), rect.top + dp(1.2f), rect.left + dp(1.2f), rect.bottom - dp(1.2f), strokePaint);
                    strokePaint.setStrokeWidth(dp(1.5f));
                    strokePaint.setColor(rgba(26, 71, 15, 0.90f));
                    c.drawLine(rect.left + dp(1.2f), rect.bottom - dp(1.3f), rect.right - dp(1.2f), rect.bottom - dp(1.3f), strokePaint);
                    c.drawLine(rect.right - dp(1.3f), rect.top + dp(1.2f), rect.right - dp(1.3f), rect.bottom - dp(1.2f), strokePaint);
                } else {
                    strokePaint.setStrokeWidth(dp(1.15f));
                    strokePaint.setColor(rgba(255, 255, 255, 0.42f));
                    c.drawLine(rect.left + dp(1.2f), rect.top + dp(1.2f), rect.right - dp(1.2f), rect.top + dp(1.2f), strokePaint);
                    c.drawLine(rect.left + dp(1.2f), rect.top + dp(1.2f), rect.left + dp(1.2f), rect.bottom - dp(1.2f), strokePaint);
                    strokePaint.setStrokeWidth(dp(1.4f));
                    strokePaint.setColor(rgba(0, 0, 0, 0.56f));
                    c.drawLine(rect.left + dp(1.2f), rect.bottom - dp(1.3f), rect.right - dp(1.2f), rect.bottom - dp(1.3f), strokePaint);
                    c.drawLine(rect.right - dp(1.3f), rect.top + dp(1.2f), rect.right - dp(1.3f), rect.bottom - dp(1.2f), strokePaint);
                }
            } else if (th.button == AppTheme.ButtonStyle.TAC_SWITCH && !isPlay) {
                fillPaint.setColor(withAlpha(acc, 0.85f));
                c.drawRect(rect.left + dp(2f), rect.top + dp(4.5f), rect.left + dp(3.5f), rect.bottom - dp(4.5f), fillPaint);
            }
            if (th.button == AppTheme.ButtonStyle.TACTILE_KEY) {
                strokePaint.setStrokeWidth(dp(0.8f));
                strokePaint.setColor(rgba(255, 224, 168, 0.34f));
                c.drawLine(rect.left + dp(2.5f), rect.top + dp(1.1f), rect.right - dp(2.5f), rect.top + dp(1.1f), strokePaint);
                strokePaint.setColor(rgba(0, 0, 0, 0.45f));
                c.drawLine(rect.left + dp(2.5f), rect.bottom - dp(1.1f), rect.right - dp(2.5f), rect.bottom - dp(1.1f), strokePaint);
                if (isPlay) {
                    fillPaint.setColor(media.playing ? withAlpha(acc, 0.98f) : rgba(232, 168, 72, 0.32f));
                    c.drawCircle(cx, rect.top + dp(3.6f), dp(1.3f), fillPaint);
                }
            }
        } else {
            if (Color.alpha(bg) > 0) {
                fillPaint.setColor(bg);
                c.drawCircle(cx, cy, r, fillPaint);
            }
            if (Color.alpha(bd) > 0) {
                strokePaint.setColor(bd);
                c.drawCircle(cx, cy, r, strokePaint);
            }
            if (th.button == AppTheme.ButtonStyle.AERO_ORB) {
                // Bottom cyan inner glow
                tmpRect.set(cx - r * 0.58f, cy + r * 0.04f, cx + r * 0.58f, cy + r * 0.64f);
                fillPaint.setColor(withAlpha(acc, isPlay ? 0.55f : 0.28f));
                c.drawOval(tmpRect, fillPaint);
                // Upper white dome specular highlight
                tmpRect.set(cx - r * 0.68f, cy - r * 0.72f, cx + r * 0.68f, cy);
                fillPaint.setColor(rgba(255, 255, 255, isPlay ? 0.46f : 0.34f));
                c.drawOval(tmpRect, fillPaint);
            } else if (th.button == AppTheme.ButtonStyle.FILIGREE_MEDALLION && r > dp(3.5f)) {
                int c2 = effAccent2(th);
                float ir = r - dp(1.8f);
                strokePaint.setStrokeWidth(dp(0.7f));
                strokePaint.setColor(withAlpha(c2, 0.65f));
                c.drawCircle(cx, cy, ir, strokePaint);
                if (isPlay) {
                    fillPaint.setColor(withAlpha(c2, 0.95f));
                    for (int i = 0; i < 4; i++) {
                        double a = i * Math.PI * 0.5;
                        c.drawCircle(cx + (float) Math.cos(a) * ir, cy + (float) Math.sin(a) * ir, dp(0.9f), fillPaint);
                    }
                }
            } else if (th.button == AppTheme.ButtonStyle.ASTRAL_GOLD && isPlay) {
                float or = r + dp(1.7f);
                strokePaint.setStrokeWidth(dp(0.75f));
                strokePaint.setColor(withAlpha(effAccent2(th), 0.45f));
                c.drawCircle(cx, cy, or, strokePaint);
                fillPaint.setColor(withAlpha(acc, 0.95f));
                for (int i = 0; i < 2; i++) {
                    double a = -0.6 + i * Math.PI;
                    c.drawCircle(cx + (float) Math.cos(a) * or, cy + (float) Math.sin(a) * or, dp(0.95f), fillPaint);
                }
            } else if (th.button == AppTheme.ButtonStyle.LIFE_BUBBLE && isPlay) {
                tmpRect.set(cx - r * 0.62f, cy - r * 0.72f, cx + r * 0.62f, cy - r * 0.04f);
                fillPaint.setColor(rgba(255, 255, 255, 0.30f));
                c.drawOval(tmpRect, fillPaint);
            } else if (th.button == AppTheme.ButtonStyle.SKILL_HEX && isPlay) {
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.95f));
                strokePaint.setColor(withAlpha(effAccent2(th), 0.62f));
                c.drawCircle(cx, cy, r + dp(1.7f), strokePaint);
                // 4 golden N/S/E/W ultimate skill ring ticks
                strokePaint.setColor(withAlpha(acc, 0.92f));
                strokePaint.setStrokeWidth(dp(1.0f));
                c.drawLine(cx, cy - r - dp(0.8f), cx, cy - r - dp(2.6f), strokePaint);
                c.drawLine(cx, cy + r + dp(0.8f), cx, cy + r + dp(2.6f), strokePaint);
                c.drawLine(cx - r - dp(0.8f), cy, cx - r - dp(2.6f), cy, strokePaint);
                c.drawLine(cx + r + dp(0.8f), cy, cx + r + dp(2.6f), cy, strokePaint);
                tmpRect.set(cx - r * 0.58f, cy - r * 0.68f, cx + r * 0.58f, cy - r * 0.08f);
                fillPaint.setColor(rgba(255, 250, 219, 0.28f));
                c.drawOval(tmpRect, fillPaint);
                // Emerald-Green Ultimate-Ready indicator orb at top-right
                float ux = cx + r * 0.72f, uy = cy - r * 0.72f;
                fillPaint.setColor(rgba(13, 20, 46, 0.96f));
                c.drawCircle(ux, uy, dp(2.3f), fillPaint);
                fillPaint.setColor(rgba(46, 232, 108, 0.98f));
                c.drawCircle(ux, uy, dp(1.55f), fillPaint);
            } else if (th.button == AppTheme.ButtonStyle.SKILL_HEX) {
                fillPaint.setColor(withAlpha(effAccent2(th), 0.92f));
                c.drawCircle(cx, cy + r - dp(0.4f), dp(0.95f), fillPaint);
            }
        }

        fillPaint.setColor(fg);
        strokePaint.setColor(fg);
        strokePaint.setStrokeWidth(dp(1.25f));

        if ("PLAY".equals(kind) || "PAUSE".equals(kind)) {
            float m = Math.max(0f, Math.min(1f, playMorphT));
            if (m <= 0.02f) {
                iconPath.reset();
                iconPath.moveTo(cx - dp(2.8f), cy - dp(4.5f));
                iconPath.lineTo(cx + dp(4.8f), cy);
                iconPath.lineTo(cx - dp(2.8f), cy + dp(4.5f));
                iconPath.close();
                c.drawPath(iconPath, fillPaint);
            } else if (m >= 0.98f) {
                c.drawRoundRect(cx - dp(3.6f), cy - dp(4.4f), cx - dp(1.1f), cy + dp(4.4f), dp(0.8f), dp(0.8f), fillPaint);
                c.drawRoundRect(cx + dp(1.1f), cy - dp(4.4f), cx + dp(3.6f), cy + dp(4.4f), dp(0.8f), dp(0.8f), fillPaint);
            } else {
                float s = m * m * (3f - 2f * m);
                // Left quad morph
                iconPath.reset();
                iconPath.moveTo(cx + dp(-2.8f + (-3.6f + 2.8f) * s), cy + dp(-4.5f + (-4.4f + 4.5f) * s));
                iconPath.lineTo(cx + dp(1.0f + (-1.1f - 1.0f) * s), cy + dp(-2.25f + (-4.4f + 2.25f) * s));
                iconPath.lineTo(cx + dp(1.0f + (-1.1f - 1.0f) * s), cy + dp(2.25f + (4.4f - 2.25f) * s));
                iconPath.lineTo(cx + dp(-2.8f + (-3.6f + 2.8f) * s), cy + dp(4.5f + (4.4f - 4.5f) * s));
                iconPath.close();
                c.drawPath(iconPath, fillPaint);
                // Right quad morph
                iconPath.reset();
                iconPath.moveTo(cx + dp(1.0f + (1.1f - 1.0f) * s), cy + dp(-2.25f + (-4.4f + 2.25f) * s));
                iconPath.lineTo(cx + dp(4.8f + (3.6f - 4.8f) * s), cy + dp(0f + (-4.4f - 0f) * s));
                iconPath.lineTo(cx + dp(4.8f + (3.6f - 4.8f) * s), cy + dp(0f + (4.4f - 0f) * s));
                iconPath.lineTo(cx + dp(1.0f + (1.1f - 1.0f) * s), cy + dp(2.25f + (4.4f - 2.25f) * s));
                iconPath.close();
                c.drawPath(iconPath, fillPaint);
            }
        } else if ("PREV".equals(kind)) {
            float kdx = -dp(2.4f) * (float) Math.sin(prevKickT * Math.PI);
            float pcx = cx + kdx;
            c.drawRect(pcx - dp(3.8f), cy - dp(3.4f), pcx - dp(2.4f), cy + dp(3.4f), fillPaint);
            iconPath.reset();
            iconPath.moveTo(pcx - dp(1.8f), cy);
            iconPath.lineTo(pcx + dp(3.6f), cy - dp(3.4f));
            iconPath.lineTo(pcx + dp(3.6f), cy + dp(3.4f));
            iconPath.close();
            c.drawPath(iconPath, fillPaint);
        } else if ("NEXT".equals(kind)) {
            float kdx = dp(2.4f) * (float) Math.sin(nextKickT * Math.PI);
            float ncx = cx + kdx;
            iconPath.reset();
            iconPath.moveTo(ncx - dp(3.6f), cy - dp(3.4f));
            iconPath.lineTo(ncx + dp(1.8f), cy);
            iconPath.lineTo(ncx - dp(3.6f), cy + dp(3.4f));
            iconPath.close();
            c.drawPath(iconPath, fillPaint);
            c.drawRect(ncx + dp(2.4f), cy - dp(3.4f), ncx + dp(3.8f), cy + dp(3.4f), fillPaint);
        } else if ("S".equals(kind)) {
            double rot = settingsGearT * (Math.PI * 0.5);
            c.drawCircle(cx, cy, dp(2.3f), strokePaint);
            for (int i = 0; i < 6; i++) {
                double a = rot + i * Math.PI / 3.0;
                c.drawLine(
                        cx + (float) Math.cos(a) * dp(3.2f),
                        cy + (float) Math.sin(a) * dp(3.2f),
                        cx + (float) Math.cos(a) * dp(4.6f),
                        cy + (float) Math.sin(a) * dp(4.6f),
                        strokePaint
                );
            }
        } else if ("G".equals(kind)) {
            c.drawCircle(cx, cy - dp(0.8f), dp(3.4f), strokePaint);
            c.drawCircle(cx - dp(1.2f), cy - dp(1.1f), dp(0.75f), fillPaint);
            c.drawCircle(cx + dp(1.2f), cy - dp(1.1f), dp(0.75f), fillPaint);
        }
        if (btnSave != -1) {
            c.restoreToCount(btnSave);
        }
    }

    private void drawSpeakerIcon(Canvas c, float cx, float cy, boolean muted, AppTheme th) {
        int fg = th.textMain;
        fillPaint.setShader(null);
        fillPaint.setColor(fg);
        strokePaint.setShader(null);
        strokePaint.setColor(fg);
        strokePaint.setStrokeWidth(dp(1.1f));

        c.drawRect(cx - dp(3.8f), cy - dp(1.6f), cx - dp(1.8f), cy + dp(1.6f), fillPaint);
        iconPath.reset();
        iconPath.moveTo(cx - dp(2.4f), cy);
        iconPath.lineTo(cx + dp(0.4f), cy - dp(3.2f));
        iconPath.lineTo(cx + dp(0.4f), cy + dp(3.2f));
        iconPath.close();
        c.drawPath(iconPath, fillPaint);

        if (muted) {
            c.drawLine(cx + dp(1.6f), cy - dp(1.8f), cx + dp(4.4f), cy + dp(1.8f), strokePaint);
            c.drawLine(cx + dp(4.4f), cy - dp(1.8f), cx + dp(1.6f), cy + dp(1.8f), strokePaint);
        } else {
            c.drawLine(cx + dp(2.0f), cy - dp(1.8f), cx + dp(2.7f), cy, strokePaint);
            c.drawLine(cx + dp(2.7f), cy, cx + dp(2.0f), cy + dp(1.8f), strokePaint);
        }
    }

    private void drawArt(Canvas c, RectF rect, float radius, boolean isCircle, AppTheme th) {
        // Ambient halo behind artwork when playing (skipped on OLED Stealth)
        if (th.bg != AppTheme.BgStyle.STEALTH && media.playing && cachedUnitGlowC1 != null) {
            float hr = rect.width() * 0.78f;
            float pulse = 0.22f + 0.14f * (float) Math.sin((SystemClock.elapsedRealtime() - animStartMs) * 0.004);
            glowPaint.setShader(cachedUnitGlowC1);
            glowPaint.setAlpha(Math.round(pulse * 255f));
            int hs = c.save();
            c.translate(rect.centerX(), rect.centerY());
            c.scale(hr, hr);
            c.drawCircle(0f, 0f, 1f, glowPaint);
            c.restoreToCount(hs);
            glowPaint.setAlpha(255);
        }

        int save = c.save();
        iconPath.reset();
        if (isCircle) {
            iconPath.addOval(rect, Path.Direction.CW);
        } else {
            iconPath.addRoundRect(rect, radius, radius, Path.Direction.CW);
        }
        c.clipPath(iconPath);

        boolean fading = (trackAnimT < 0.999f);
        float te = trackAnimT * trackAnimT * (3f - 2f * trackAnimT);

        if ((media.artwork != null && !media.artwork.isRecycled())
                || (fading && prevArtwork != null && !prevArtwork.isRecycled())) {
            if (isCircle && media.playing) {
                float angle = (float) (((SystemClock.elapsedRealtime() - animStartMs) * 0.022) % 360.0);
                c.rotate(angle, rect.centerX(), rect.centerY());
            }
            if (fading && prevArtwork != null && !prevArtwork.isRecycled()) {
                float sOld = 1f - 0.12f * te;
                int os = c.save();
                c.scale(sOld, sOld, rect.centerX(), rect.centerY());
                artPaint.setAlpha(Math.max(0, Math.min(255, Math.round((1f - te) * 255f))));
                c.drawBitmap(prevArtwork, null, rect, artPaint);
                c.restoreToCount(os);
            }
            if (media.artwork != null && !media.artwork.isRecycled()) {
                if (fading) {
                    float sNew = 1.10f - 0.10f * te;
                    int ns = c.save();
                    c.scale(sNew, sNew, rect.centerX(), rect.centerY());
                    artPaint.setAlpha(Math.max(0, Math.min(255, Math.round(te * 255f))));
                    c.drawBitmap(media.artwork, null, rect, artPaint);
                    c.restoreToCount(ns);
                } else {
                    artPaint.setAlpha(255);
                    c.drawBitmap(media.artwork, null, rect, artPaint);
                }
            }
            artPaint.setAlpha(255);
        } else {
            fillPaint.setShader(null);
            fillPaint.setColor(rgba(255, 255, 255, 0.14f));
            c.drawRect(rect, fillPaint);
            float cx = rect.centerX();
            float cy = rect.centerY();
            float s = rect.width() / 24f;
            strokePaint.setShader(null);
            strokePaint.setColor(withAlpha(effAccent2(th), 0.78f));
            strokePaint.setStrokeWidth(Math.max(dp(0.8f), 1.15f * s));
            c.drawCircle(cx, cy, rect.width() * 0.34f, strokePaint);
            float tw = rect.width() * 0.16f;
            float thTri = rect.height() * 0.19f;
            float ox = rect.width() * 0.03f;
            iconPath.reset();
            iconPath.moveTo(cx - tw * 0.72f + ox, cy - thTri);
            iconPath.lineTo(cx + tw * 1.15f + ox, cy);
            iconPath.lineTo(cx - tw * 0.72f + ox, cy + thTri);
            iconPath.close();
            fillPaint.setColor(withAlpha(effAccent1(th), 0.96f));
            c.drawPath(iconPath, fillPaint);
        }
        if (th.art == AppTheme.ArtStyle.AERO_JEWEL) {
            fillPaint.setShader(null);
            fillPaint.setColor(rgba(255, 255, 255, 0.20f));
            tmpRect.set(rect.left, rect.top, rect.right, rect.top + rect.height() * 0.46f);
            c.drawRect(tmpRect, fillPaint);
        }
        c.restoreToCount(save);

        // Thin white concentric inner disc ring for YouTube Music spinning disc
        if (th.art == AppTheme.ArtStyle.YT_DISC && isCircle) {
            strokePaint.setShader(null);
            strokePaint.setStrokeWidth(dp(0.95f));
            strokePaint.setColor(rgba(255, 255, 255, 0.55f));
            c.drawCircle(rect.centerX(), rect.centerY(), rect.width() * 0.34f, strokePaint);
        }

        // Vinyl / Cassette Reel hub in Pill mode
        if ((th.art == AppTheme.ArtStyle.VINYL || th.art == AppTheme.ArtStyle.CASSETTE_REEL) && isCircle) {
            float cx = rect.centerX();
            float cy = rect.centerY();
            strokePaint.setShader(null);
            strokePaint.setStrokeWidth(dp(0.8f));
            strokePaint.setColor(rgba(0, 0, 0, 0.36f));
            c.drawCircle(cx, cy, rect.width() * 0.35f, strokePaint);
            fillPaint.setShader(null);
            fillPaint.setColor(rgba(16, 12, 8, 0.92f));
            c.drawCircle(cx, cy, dp(2.4f), fillPaint);
            strokePaint.setColor(rgba(242, 204, 132, 0.65f));
            c.drawCircle(cx, cy, dp(2.4f), strokePaint);
            if (th.art == AppTheme.ArtStyle.CASSETTE_REEL) {
                double baseA = media.playing ? ((SystemClock.elapsedRealtime() - animStartMs) * 0.0022) : 0.0;
                strokePaint.setStrokeWidth(dp(0.9f));
                for (int i = 0; i < 3; i++) {
                    double a = baseA + i * (2.0 * Math.PI / 3.0);
                    c.drawLine(
                            cx + (float) Math.cos(a) * dp(2.4f),
                            cy + (float) Math.sin(a) * dp(2.4f),
                            cx + (float) Math.cos(a) * (rect.width() * 0.28f),
                            cy + (float) Math.sin(a) * (rect.height() * 0.28f),
                            strokePaint
                    );
                }
            }
        }

        strokePaint.setShader(null);
        int bCol;
        float bW = dp(0.9f);
        switch (th.art) {
            case NEON_FRAME:
                bCol = withAlpha(effAccent1(th), 0.92f);
                bW = dp(1.25f);
                break;
            case HYPER_SQUIRCLE:
                bCol = withAlpha(effAccent1(th), 0.72f);
                bW = dp(1.1f);
                break;
            case CASSETTE_REEL:
                bCol = rgba(224, 173, 92, 0.84f);
                bW = dp(1.2f);
                break;
            case AERO_JEWEL:
                bCol = rgba(235, 250, 255, 0.86f);
                bW = dp(1.2f);
                break;
            case WA_AVATAR:
                bCol = withAlpha(effAccent1(th), 0.72f);
                bW = dp(1.1f);
                break;
            case YT_DISC:
                bCol = withAlpha(effAccent1(th), 0.78f);
                bW = dp(1.1f);
                break;
            case POCKET_WATCH:
                bCol = withAlpha(effAccent2(th), 0.84f);
                bW = dp(1.15f);
                break;
            case ZZZ_TAPE:
                bCol = withAlpha(effAccent1(th), 0.90f);
                bW = dp(1.25f);
                break;
            case STELLAR_ORB:
                bCol = withAlpha(effAccent1(th), 0.82f);
                bW = dp(1.1f);
                break;
            case DISCORD_AVATAR:
                bCol = media.playing ? withAlpha(effAccent2(th), 0.88f) : rgba(255, 255, 255, 0.25f);
                bW = dp(media.playing ? 1.35f : 0.95f);
                break;
            case ITEM_SLOT:
                bCol = rgba(139, 139, 139, 0.92f);
                bW = dp(1.2f);
                break;
            case TAC_RETICLE:
                bCol = withAlpha(effAccent1(th), 0.76f);
                bW = dp(1.1f);
                break;
            case CRYSTAL_PORTRAIT:
                bCol = rgba(255, 255, 255, 0.92f);
                bW = dp(1.3f);
                break;
            case HERO_FRAME:
                bCol = withAlpha(effAccent1(th), 0.92f);
                bW = dp(1.4f);
                break;
            case CIRCLE:
                bCol = rgba(255, 255, 255, 0.82f);
                bW = dp(1.2f);
                break;
            case VINYL:
                bCol = withAlpha(effAccent1(th), 0.65f);
                bW = dp(1.05f);
                break;
            default:
                bCol = th.isLight ? rgba(255, 255, 255, 0.72f) : rgba(255, 255, 255, 0.42f);
                break;
        }
        strokePaint.setStrokeWidth(bW);
        strokePaint.setColor(bCol);
        c.drawPath(iconPath, strokePaint);

        // Signature WhatsApp / Discord green online badge dot at bottom-right of avatar
        if ((th.art == AppTheme.ArtStyle.WA_AVATAR || th.art == AppTheme.ArtStyle.DISCORD_AVATAR) && rect.width() >= dp(20f)) {
            float r = rect.width() * 0.5f;
            float bx = rect.right - r * 0.22f;
            float by = rect.bottom - r * 0.22f;
            float dotR = Math.max(dp(2.6f), Math.min(dp(4.8f), rect.width() * 0.12f));
            fillPaint.setShader(null);
            fillPaint.setColor(th.art == AppTheme.ArtStyle.DISCORD_AVATAR ? effAccent2(th) : effAccent1(th));
            c.drawCircle(bx, by, dotR, fillPaint);
            strokePaint.setStrokeWidth(dp(1.2f));
            strokePaint.setColor(th.art == AppTheme.ArtStyle.DISCORD_AVATAR ? Color.rgb(43, 45, 49) : Color.rgb(11, 20, 26));
            c.drawCircle(bx, by, dotR, strokePaint);
        }
        // Extra theme-specific artwork overlays
        if (th.art == AppTheme.ArtStyle.POCKET_WATCH && isCircle) {
            float cx = rect.centerX();
            float cy = rect.centerY();
            int c2 = effAccent2(th);
            strokePaint.setShader(null);
            strokePaint.setStrokeWidth(dp(0.8f));
            strokePaint.setColor(withAlpha(c2, 0.78f));
            c.drawCircle(cx, cy, rect.width() * 0.42f, strokePaint);
            fillPaint.setShader(null);
            fillPaint.setColor(rgba(224, 235, 250, 0.80f));
            for (int i = 0; i < 12; i++) {
                double a = i * (2.0 * Math.PI / 12.0);
                if (i % 3 == 0) {
                    float r0 = rect.width() * 0.35f;
                    float r1 = rect.width() * 0.46f;
                    c.drawLine(cx + (float) Math.cos(a) * r0, cy + (float) Math.sin(a) * r0,
                            cx + (float) Math.cos(a) * r1, cy + (float) Math.sin(a) * r1, strokePaint);
                } else {
                    float rd = rect.width() * 0.415f;
                    c.drawCircle(cx + (float) Math.cos(a) * rd, cy + (float) Math.sin(a) * rd, dp(0.65f), fillPaint);
                }
            }
            if (rect.width() >= dp(32f)) {
                fillPaint.setColor(withAlpha(c2, 0.85f));
                c.drawRect(cx - dp(1.6f), rect.top - dp(2.8f), cx + dp(1.6f), rect.top + dp(0.2f), fillPaint);
                tmpRect.set(cx - dp(2.5f), rect.top - dp(5.4f), cx + dp(2.5f), rect.top - dp(2.4f));
                c.drawOval(tmpRect, strokePaint);
            }
        } else if (th.art == AppTheme.ArtStyle.ZZZ_TAPE) {
            int c2 = effAccent2(th);
            if (isCircle) {
                float cx = rect.centerX();
                float cy = rect.centerY();
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.95f));
                strokePaint.setColor(rgba(0, 0, 0, 0.42f));
                c.drawCircle(cx, cy, rect.width() * 0.36f, strokePaint);
                double baseA = media.playing ? ((SystemClock.elapsedRealtime() - animStartMs) * 0.0022) : 0.0;
                strokePaint.setColor(withAlpha(c2, 0.94f));
                strokePaint.setStrokeWidth(dp(1.4f));
                for (int i = 0; i < 3; i++) {
                    double a = baseA + i * (2.0 * Math.PI / 3.0);
                    c.drawLine(cx + (float) Math.cos(a) * dp(3.4f), cy + (float) Math.sin(a) * dp(3.4f),
                            cx + (float) Math.cos(a) * (rect.width() * 0.34f), cy + (float) Math.sin(a) * (rect.height() * 0.34f), strokePaint);
                }
                strokePaint.setStrokeWidth(dp(1.35f));
                strokePaint.setColor(withAlpha(effAccent1(th), 0.95f));
                c.drawCircle(cx, cy, dp(3.3f), strokePaint);
                fillPaint.setShader(null);
                fillPaint.setColor(rgba(15, 15, 18, 0.96f));
                c.drawCircle(cx, cy, dp(1.4f), fillPaint);
            } else {
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(1.4f));
                strokePaint.setColor(withAlpha(c2, 0.95f));
                float tk = dp(4.5f);
                c.drawLine(rect.left, rect.top, rect.left + tk, rect.top, strokePaint);
                c.drawLine(rect.left, rect.top, rect.left, rect.top + tk, strokePaint);
                c.drawLine(rect.right, rect.bottom, rect.right - tk, rect.bottom, strokePaint);
                c.drawLine(rect.right, rect.bottom, rect.right, rect.bottom - tk, strokePaint);
            }
        } else if (th.art == AppTheme.ArtStyle.STELLAR_ORB) {
            int c2 = effAccent2(th);
            if (isCircle) {
                float cx = rect.centerX();
                float cy = rect.centerY();
                float or = rect.width() * 0.39f;
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.85f));
                strokePaint.setColor(withAlpha(c2, 0.62f));
                c.drawCircle(cx, cy, or, strokePaint);
                double baseA = media.playing ? ((SystemClock.elapsedRealtime() - animStartMs) * 0.0018) : 0.0;
                fillPaint.setShader(null);
                fillPaint.setColor(withAlpha(effAccent1(th), 0.96f));
                for (int i = 0; i < 2; i++) {
                    double a = baseA + i * Math.PI;
                    c.drawCircle(cx + (float) Math.cos(a) * or, cy + (float) Math.sin(a) * or, dp(1.15f), fillPaint);
                }
            } else {
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.85f));
                strokePaint.setColor(withAlpha(c2, 0.68f));
                float tk = dp(3.4f);
                c.drawLine(rect.left + dp(2f), rect.top + dp(2f), rect.left + dp(2f) + tk, rect.top + dp(2f), strokePaint);
                c.drawLine(rect.left + dp(2f), rect.top + dp(2f), rect.left + dp(2f), rect.top + dp(2f) + tk, strokePaint);
                c.drawLine(rect.right - dp(2f), rect.bottom - dp(2f), rect.right - dp(2f) - tk, rect.bottom - dp(2f), strokePaint);
                c.drawLine(rect.right - dp(2f), rect.bottom - dp(2f), rect.right - dp(2f), rect.bottom - dp(2f) - tk, strokePaint);
                float sx = rect.right - dp(1.6f), sy = rect.top + dp(1.6f), sl = dp(3.5f), tw = dp(0.85f);
                fillPaint.setShader(null);
                fillPaint.setColor(withAlpha(effAccent1(th), 0.96f));
                iconPath.reset();
                iconPath.moveTo(sx, sy - sl);
                iconPath.lineTo(sx + tw, sy - tw);
                iconPath.lineTo(sx + sl, sy);
                iconPath.lineTo(sx + tw, sy + tw);
                iconPath.lineTo(sx, sy + sl);
                iconPath.lineTo(sx - tw, sy + tw);
                iconPath.lineTo(sx - sl, sy);
                iconPath.lineTo(sx - tw, sy - tw);
                iconPath.close();
                c.drawPath(iconPath, fillPaint);
                fillPaint.setColor(rgba(255, 252, 240, 1f));
                c.drawCircle(sx, sy, dp(0.85f), fillPaint);
            }
        } else if (th.art == AppTheme.ArtStyle.ITEM_SLOT) {
            strokePaint.setShader(null);
            strokePaint.setStrokeWidth(dp(0.95f));
            strokePaint.setColor(rgba(46, 46, 46, 0.90f));
            c.drawLine(rect.left + dp(0.9f), rect.top + dp(0.9f), rect.right - dp(0.9f), rect.top + dp(0.9f), strokePaint);
            c.drawLine(rect.left + dp(0.9f), rect.top + dp(0.9f), rect.left + dp(0.9f), rect.bottom - dp(0.9f), strokePaint);
            strokePaint.setColor(rgba(255, 255, 255, 0.72f));
            c.drawLine(rect.left + dp(0.9f), rect.bottom - dp(0.9f), rect.right - dp(0.9f), rect.bottom - dp(0.9f), strokePaint);
            c.drawLine(rect.right - dp(0.9f), rect.top + dp(0.9f), rect.right - dp(0.9f), rect.bottom - dp(0.9f), strokePaint);
            // Active/selected hotbar bright #E8E8E8 border + black outer pixel outline
            strokePaint.setStrokeWidth(dp(1.6f));
            strokePaint.setColor(rgba(232, 232, 232, 0.95f));
            c.drawRect(rect.left - dp(0.8f), rect.top - dp(0.8f), rect.right + dp(0.8f), rect.bottom + dp(0.8f), strokePaint);
            strokePaint.setStrokeWidth(dp(0.9f));
            strokePaint.setColor(rgba(0, 0, 0, 0.92f));
            c.drawRect(rect.left - dp(1.6f), rect.top - dp(1.6f), rect.right + dp(1.6f), rect.bottom + dp(1.6f), strokePaint);
        } else if (th.art == AppTheme.ArtStyle.TAC_RETICLE) {
            strokePaint.setShader(null);
            strokePaint.setStrokeWidth(dp(1.05f));
            strokePaint.setColor(withAlpha(effAccent1(th), 0.80f));
            if (isCircle) {
                float cx = rect.centerX();
                float cy = rect.centerY();
                float rr = rect.width() * 0.42f;
                c.drawLine(cx - rr, cy, cx - rr * 0.52f, cy, strokePaint);
                c.drawLine(cx + rr * 0.52f, cy, cx + rr, cy, strokePaint);
                c.drawLine(cx, cy - rr, cx, cy - rr * 0.52f, strokePaint);
                c.drawLine(cx, cy + rr * 0.52f, cx, cy + rr, strokePaint);
            } else {
                float tk = dp(4f);
                c.drawLine(rect.left, rect.top, rect.left + tk, rect.top, strokePaint);
                c.drawLine(rect.left, rect.top, rect.left, rect.top + tk, strokePaint);
                c.drawLine(rect.right, rect.top, rect.right - tk, rect.top, strokePaint);
                c.drawLine(rect.right, rect.top, rect.right, rect.top + tk, strokePaint);
                c.drawLine(rect.left, rect.bottom, rect.left + tk, rect.bottom, strokePaint);
                c.drawLine(rect.left, rect.bottom, rect.left, rect.bottom - tk, strokePaint);
                c.drawLine(rect.right, rect.bottom, rect.right - tk, rect.bottom, strokePaint);
                c.drawLine(rect.right, rect.bottom, rect.right, rect.bottom - tk, strokePaint);
            }
        } else if (th.art == AppTheme.ArtStyle.CRYSTAL_PORTRAIT) {
            float dx = rect.right - dp(2.5f), dy = rect.top + dp(2.5f);
            float dh = isCircle ? dp(3.6f) : dp(5.0f), dw = dh * 0.56f;
            drawTri(c, dx, dy - dh, dx - dw, dy, dx, dy + dh, rgba(97, 245, 102, 0.98f));
            drawTri(c, dx, dy - dh, dx, dy + dh, dx + dw, dy, rgba(20, 158, 51, 0.98f));
            strokePaint.setShader(null);
            strokePaint.setStrokeWidth(dp(0.8f));
            strokePaint.setColor(rgba(255, 255, 255, 0.88f));
            c.drawLine(dx, dy - dh, dx - dw, dy, strokePaint);
        } else if (th.art == AppTheme.ArtStyle.HERO_FRAME) {
            int c1 = effAccent1(th);
            int c2 = effAccent2(th);
            if (media.playing) {
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.85f));
                strokePaint.setColor(withAlpha(c2, 0.48f));
                if (isCircle) {
                    c.drawCircle(rect.centerX(), rect.centerY(), rect.width() * 0.5f + dp(1.2f), strokePaint);
                } else {
                    tmpRect.set(rect.left - dp(1.2f), rect.top - dp(1.2f), rect.right + dp(1.2f), rect.bottom + dp(1.2f));
                    c.drawRoundRect(tmpRect, dp(6.4f), dp(6.4f), strokePaint);
                }
            }
            float cx = rect.centerX();
            int gold = withAlpha(c1, 0.96f);
            int cyan = withAlpha(c2, 0.98f);
            if (isCircle) {
                float ty = rect.top + dp(0.7f);
                drawTri(c, cx - dp(2.7f), ty + dp(1.3f), cx, ty - dp(1.9f), cx + dp(2.7f), ty + dp(1.3f), gold);
                fillPaint.setColor(cyan);
                c.drawCircle(cx, ty + dp(0.4f), dp(0.75f), fillPaint);
            } else {
                float sd = dp(1.7f);
                float[][] pts = new float[][]{
                        {rect.left + dp(0.6f), rect.top + dp(0.6f)},
                        {rect.right - dp(0.6f), rect.top + dp(0.6f)},
                        {rect.left + dp(0.6f), rect.bottom - dp(0.6f)},
                        {rect.right - dp(0.6f), rect.bottom - dp(0.6f)}
                };
                for (float[] p : pts) {
                    drawTri(c, p[0], p[1] - sd, p[0] - sd, p[1], p[0], p[1] + sd, gold);
                    drawTri(c, p[0], p[1] - sd, p[0], p[1] + sd, p[0] + sd, p[1], gold);
                }
                float ty = rect.top;
                drawTri(c, cx - dp(4.5f), ty + dp(1.2f), cx - dp(1.5f), ty - dp(2.8f), cx, ty + dp(0.6f), gold);
                drawTri(c, cx, ty + dp(0.6f), cx + dp(1.5f), ty - dp(2.8f), cx + dp(4.5f), ty + dp(1.2f), gold);
                drawTri(c, cx, ty - dp(3.2f), cx - dp(1.6f), ty - dp(0.4f), cx, ty + dp(1.9f), cyan);
                drawTri(c, cx, ty - dp(3.2f), cx, ty + dp(1.9f), cx + dp(1.6f), ty - dp(0.4f), cyan);
                // Emerald-Green Ultimate-Ready dot at top-right corner
                float ux = rect.right - dp(2.6f), uy = rect.top + dp(2.6f);
                fillPaint.setColor(gold);
                c.drawCircle(ux, uy, dp(2.5f), fillPaint);
                fillPaint.setColor(rgba(46, 232, 108, 0.99f));
                c.drawCircle(ux, uy, dp(1.7f), fillPaint);
                // Lv. 15 beveled gold Hero Shield badge at bottom-right corner
                float lx = rect.right - dp(3.2f), ly = rect.bottom - dp(3.2f);
                float ld = dp(3.4f);
                int dark = rgba(13, 20, 46, 0.96f);
                drawTri(c, lx, ly - ld, lx - ld * 0.88f, ly, lx, ly + ld, dark);
                drawTri(c, lx, ly - ld, lx, ly + ld, lx + ld * 0.88f, ly, dark);
                float ldi = dp(1.9f);
                drawTri(c, lx, ly - ldi, lx - ldi * 0.8f, ly, lx, ly + ldi, gold);
                drawTri(c, lx, ly - ldi, lx, ly + ldi, lx + ldi * 0.8f, ly, gold);
                // Mini crimson-gold dual underline along bottom edge of portrait
                float bw = Math.max(dp(10f), rect.width() - dp(10.5f));
                float bx = rect.left + dp(3.5f), by = rect.bottom - dp(4.2f);
                fillPaint.setColor(cyan);
                tmpRect.set(bx, by, bx + bw, by + dp(1.45f));
                c.drawRoundRect(tmpRect, dp(0.7f), dp(0.7f), fillPaint);
                fillPaint.setColor(gold);
                tmpRect.set(bx, by + dp(1.8f), bx + bw * 0.80f, by + dp(2.8f));
                c.drawRoundRect(tmpRect, dp(0.5f), dp(0.5f), fillPaint);
            }
        }
    }

    private void drawTri(Canvas c, float x1, float y1, float x2, float y2, float x3, float y3, int col) {
        fillPaint.setShader(null);
        fillPaint.setColor(col);
        iconPath.reset();
        iconPath.moveTo(x1, y1);
        iconPath.lineTo(x2, y2);
        iconPath.lineTo(x3, y3);
        iconPath.close();
        c.drawPath(iconPath, fillPaint);
    }

    private void ensureMcFonts() {
        if (mcFontAttempted) return;
        mcFontAttempted = true;
        try {
            tfMcRegular = appCtx.getResources().getFont(R.font.mc_font);
            tfMcBold = appCtx.getResources().getFont(R.font.mc_font_bold);
        } catch (Throwable ignored) {
            tfMcRegular = null;
            tfMcBold = null;
        }
    }

    private Typeface tfRegular(AppTheme th) {
        if (th.id == AppTheme.MINECRAFT) {
            ensureMcFonts();
            if (tfMcRegular != null) return tfMcRegular;
        }
        return Typeface.DEFAULT;
    }

    private Typeface tfBold(AppTheme th) {
        if (th.id == AppTheme.MINECRAFT) {
            ensureMcFonts();
            if (tfMcBold != null) return tfMcBold;
        }
        return TF_BOLD;
    }

    private float textDp(AppTheme th, float dpVal) {
        return dp(th.id == AppTheme.MINECRAFT ? dpVal * 0.86f : dpVal);
    }

    private static String formatTime(long ms) {
        long total = Math.max(0L, ms / 1000L);
        long min = total / 60L;
        long sec = total % 60L;
        return sec < 10L ? (min + ":0" + sec) : (min + ":" + sec);
    }

    private static float clamp01(float v) {
        return Math.max(0f, Math.min(1f, v));
    }

    private static int rgba(int r, int g, int b, float a) {
        return Color.argb(Math.max(0, Math.min(255, Math.round(a * 255f))), r, g, b);
    }

    private static int withAlpha(int color, float a) {
        return Color.argb(Math.max(0, Math.min(255, Math.round(a * 255f))), Color.red(color), Color.green(color), Color.blue(color));
    }

    private static int lerpColor(int c1, int c2, float t) {
        int r = Math.round(Color.red(c1) + (Color.red(c2) - Color.red(c1)) * t);
        int g = Math.round(Color.green(c1) + (Color.green(c2) - Color.green(c1)) * t);
        int b = Math.round(Color.blue(c1) + (Color.blue(c2) - Color.blue(c1)) * t);
        return Color.rgb(r, g, b);
    }

    private static int stepColor(int c1, int c2, float t) {
        int r = stepChannel(Color.red(c1), Color.red(c2), t);
        int g = stepChannel(Color.green(c1), Color.green(c2), t);
        int b = stepChannel(Color.blue(c1), Color.blue(c2), t);
        return Color.rgb(r, g, b);
    }

    private void ensureUnitShaders(int c1, int c2) {
        if (cachedUnitWhiteGlow == null) {
            cachedUnitWhiteGlow = new RadialGradient(
                    0f, 0f, 1f,
                    rgba(255, 255, 255, 0.34f), Color.TRANSPARENT,
                    Shader.TileMode.CLAMP
            );
        }
        if (cachedUnitGlowC1 == null || c1 != unitGlowC1Color) {
            unitGlowC1Color = c1;
            cachedUnitGlowC1 = new RadialGradient(
                    0f, 0f, 1f,
                    withAlpha(c1, 0.42f), Color.TRANSPARENT,
                    Shader.TileMode.CLAMP
            );
        }
        if (cachedUnitGlowC2 == null || c2 != unitGlowC2Color) {
            unitGlowC2Color = c2;
            cachedUnitGlowC2 = new RadialGradient(
                    0f, 0f, 1f,
                    withAlpha(c2, 0.36f), Color.TRANSPARENT,
                    Shader.TileMode.CLAMP
            );
        }
    }

    private void drawDynamicOptics(Canvas c, float w, float h, AppTheme th, int c1, int c2, float t) {
        // Drifting dual-tone aurora orbs (zero per-frame shader allocations via translate+scale)
        if (media.playing && (th.bg == AppTheme.BgStyle.AURORA || th.bg == AppTheme.BgStyle.BENTO
                || th.bg == AppTheme.BgStyle.HYPER_OS || th.bg == AppTheme.BgStyle.LIFE_HUD
                || th.bg == AppTheme.BgStyle.ASTRAL_EXPRESS)) {
            if (cachedUnitGlowC1 != null) {
                float ox = w * (0.20f + 0.14f * (float) Math.sin(t * 0.42));
                float oy = h * (0.30f + 0.16f * (float) Math.cos(t * 0.31));
                int s = c.save();
                glowPaint.setShader(cachedUnitGlowC1);
                glowPaint.setAlpha(th.bg == AppTheme.BgStyle.ASTRAL_EXPRESS ? 115 : 150);
                c.translate(ox, oy);
                c.scale(w * 0.56f, h * 0.86f);
                c.drawCircle(0f, 0f, 1f, glowPaint);
                c.restoreToCount(s);
            }
            if (cachedUnitGlowC2 != null) {
                float ox = w * (0.82f + 0.12f * (float) Math.cos(t * 0.37));
                float oy = h * (0.76f + 0.14f * (float) Math.sin(t * 0.27));
                int s = c.save();
                glowPaint.setShader(cachedUnitGlowC2);
                glowPaint.setAlpha(th.bg == AppTheme.BgStyle.ASTRAL_EXPRESS ? 110 : 140);
                c.translate(ox, oy);
                c.scale(w * 0.52f, h * 0.82f);
                c.drawCircle(0f, 0f, 1f, glowPaint);
                c.restoreToCount(s);
            }
            glowPaint.setAlpha(255);
        }

        // Subtle drifting internal caustic light ribbon (skipped on OLED Stealth & Minecraft)
        if (media.playing && th.bg != AppTheme.BgStyle.STEALTH && th.bg != AppTheme.BgStyle.MINECRAFT_GUI && cachedUnitWhiteGlow != null) {
            float cx = w * (0.18f + 0.64f * (0.5f + 0.5f * (float) Math.sin(t * 0.28)));
            int s = c.save();
            glowPaint.setShader(cachedUnitWhiteGlow);
            glowPaint.setAlpha(48);
            c.translate(cx, h * 0.16f);
            c.scale(w * 0.38f, h * 0.52f);
            c.drawCircle(0f, 0f, 1f, glowPaint);
            c.restoreToCount(s);
            glowPaint.setAlpha(255);
        }

        // Expanding theme-switch luminous wave
        if (themePulseT > 0.01f) {
            float p = 1f - themePulseT;
            float ease = 1f - (1f - p) * (1f - p) * (1f - p);
            float maxR = (float) Math.sqrt(w * w + h * h) * 0.65f;
            float rad = maxR * ease;
            fillPaint.setShader(null);
            fillPaint.setColor(withAlpha(c1, 0.11f * themePulseT));
            c.drawCircle(w * 0.5f, h * 0.5f, rad, fillPaint);
            strokePaint.setShader(null);
            strokePaint.setStrokeWidth(dp(1.8f * themePulseT + 0.5f));
            strokePaint.setColor(rgba(255, 255, 255, 0.38f * themePulseT));
            c.drawCircle(w * 0.5f, h * 0.5f, rad, strokePaint);
        }
    }

    private void drawThemeAmbientFx(Canvas c, float w, float h, AppTheme th, int c1, int c2, float t) {
        boolean eco = (prefs.fpsMode == AppPrefs.FPS_ECO);
        fillPaint.setShader(null);
        strokePaint.setShader(null);

        switch (th.bg) {
            case SILVER_FILIGREE: {
                // 3 interlocking counter-rotating Clockwork gears (zero allocations)
                float phase0 = t * 0.45f;
                drawAnimatedGear(c, w - dp(19f), h - dp(15f), dp(13.5f), 10, phase0, rgba(219, 230, 245, 0.11f));
                int gc2 = withAlpha(c2, 0.13f);
                drawAnimatedGear(c, w - dp(38f), h - dp(8f), dp(9f), 8, -phase0 * (10f / 8f) + 0.39f, gc2);
                drawAnimatedGear(c, w - dp(10f), h - dp(34f), dp(5.8f), 6, -phase0 * (10f / 6f) + 0.26f, gc2);
                int n = eco ? 3 : 5;
                for (int i = 0; i < n; i++) {
                    float prog = frac01(t * 0.075f + i * 0.23f);
                    float px = w * (0.14f + ((i * 0.26f) % 0.74f)) + (float) Math.sin(t * 0.8 + i) * dp(2.5f);
                    float py = h * (1.02f - prog * 1.06f);
                    float fade = (float) Math.sin(prog * Math.PI);
                    fillPaint.setColor(withAlpha(c2, 0.30f * fade));
                    c.drawCircle(px, py, dp(1.0f), fillPaint);
                }
                break;
            }
            case ASTRAL_EXPRESS: {
                // Orbiting golden bead on gold arc
                double ba = -2.2 + t * 0.38;
                float ecx = w * 0.82f, ecy = h * 0.35f, erx = w * 0.48f, ery = h * 0.85f;
                float bx = ecx + (float) Math.cos(ba) * erx;
                float by = ecy + (float) Math.sin(ba) * ery;
                fillPaint.setColor(withAlpha(c1, 0.26f));
                c.drawCircle(bx, by, dp(3.4f), fillPaint);
                fillPaint.setColor(withAlpha(c1, 0.96f));
                c.drawCircle(bx, by, dp(1.5f), fillPaint);
                // 3 twinkling 4-point Honkai starbursts (zero allocations)
                drawStarburst(c, w * 0.74f, Math.min(dp(12f), h * 0.34f), dp(3.8f), t, 0f, c1);
                drawStarburst(c, w * 0.89f, Math.min(dp(19f), h * 0.62f), dp(3.0f), t, 2.1f, c2);
                drawStarburst(c, w * 0.60f, Math.max(dp(9f), h - dp(15f)), dp(2.7f), t, 4.2f, c1);
                // Periodic diagonal warp comets
                if (media.playing) {
                    for (int i = 0; i < 2; i++) {
                        float cyc = frac01(t * 0.28f + i * 0.52f);
                        if (cyc < 0.32f) {
                            float p = cyc / 0.32f;
                            float fade = (float) Math.sin(p * Math.PI);
                            float hx = w * (0.14f + i * 0.34f + p * 0.58f);
                            float hy = h * (0.06f + i * 0.18f + p * 0.52f);
                            strokePaint.setStrokeWidth(dp(1.1f));
                            strokePaint.setColor(withAlpha(i == 0 ? c1 : c2, 0.54f * fade));
                            c.drawLine(hx - dp(15f), hy - dp(10f), hx, hy, strokePaint);
                            fillPaint.setColor(rgba(255, 252, 240, 0.88f * fade));
                            c.drawCircle(hx, hy, dp(1.1f), fillPaint);
                        }
                    }
                }
                break;
            }
            case AERO_GLASS: {
                float sx = -w * 0.25f + frac01(t * 0.09f) * (w * 1.5f);
                strokePaint.setStrokeWidth(dp(14f));
                strokePaint.setColor(rgba(255, 255, 255, 0.075f));
                c.drawLine(sx, -dp(8f), sx + w * 0.22f, h + dp(8f), strokePaint);
                int n = eco ? 4 : 7;
                for (int i = 0; i < n; i++) {
                    float prog = frac01(t * (0.09f + 0.02f * (i % 3)) + i * 0.16f);
                    float bx = w * (0.10f + ((i * 0.23f + 0.07f) % 0.82f)) + (float) Math.sin(t * 1.4 + i * 1.8) * dp(3.5f);
                    float by = h * (1.08f - prog * 1.2f);
                    float br = dp(2.2f + (i % 3) * 1.3f);
                    float fade = (float) Math.sin(prog * Math.PI);
                    fillPaint.setColor(rgba(192, 245, 255, 0.11f * fade));
                    c.drawCircle(bx, by, br, fillPaint);
                    strokePaint.setStrokeWidth(dp(0.7f));
                    strokePaint.setColor(rgba(255, 255, 255, 0.36f * fade));
                    c.drawCircle(bx, by, br, strokePaint);
                    fillPaint.setColor(rgba(255, 255, 255, 0.56f * fade));
                    c.drawCircle(bx - br * 0.34f, by - br * 0.34f, Math.max(dp(0.5f), br * 0.24f), fillPaint);
                }
                break;
            }
            case MYTHIC_CREST: {
                int n = eco ? 4 : 7;
                for (int i = 0; i < n; i++) {
                    float prog = frac01(t * (0.12f + 0.02f * (i % 3)) + i * 0.17f);
                    float px = w * (0.10f + ((i * 0.24f) % 0.80f)) + (float) Math.sin(t * 1.5 + i * 1.6) * dp(3f);
                    float py = h * (1.04f - prog * 1.12f);
                    float fade = (float) Math.sin(prog * Math.PI);
                    fillPaint.setColor(withAlpha(i % 2 == 0 ? c1 : c2, 0.36f * fade));
                    c.drawCircle(px, py, dp(1.0f + (i % 2) * 0.45f), fillPaint);
                }
                float ms = Math.max(dp(16f), Math.min(dp(34f), h * 0.52f));
                float mx = w - ms - dp(9f);
                float my = (h - ms) * 0.52f;
                float pulse = frac01(t * 1.1f);
                strokePaint.setStrokeWidth(dp(0.75f));
                strokePaint.setColor(rgba(156, 61, 255, 0.55f * (1f - pulse)));
                c.drawCircle(mx + ms * 0.32f, my + ms * 0.32f, dp(1.4f + pulse * 3.5f), strokePaint);
                float tp = frac01(t * 1.1f + 0.5f);
                strokePaint.setColor(rgba(15, 194, 132, 0.55f * (1f - tp)));
                c.drawCircle(mx + ms * 0.68f, my + ms * 0.68f, dp(1.4f + tp * 3.5f), strokePaint);
                break;
            }
            case TACTICAL_HUD: {
                float ms = Math.max(dp(16f), Math.min(dp(34f), h * 0.52f));
                float rcx = w - ms * 0.5f - dp(9f);
                float rcy = h * 0.52f;
                float rr = ms * 0.46f;
                double ang = t * 1.7;
                for (int s = 0; s < 4; s++) {
                    double a = ang - s * 0.16;
                    strokePaint.setStrokeWidth(dp(s == 0 ? 1.1f : 0.8f));
                    strokePaint.setColor(withAlpha(c2, 0.28f * (1f - s * 0.24f)));
                    c.drawLine(rcx, rcy, rcx + (float) Math.cos(a) * rr, rcy + (float) Math.sin(a) * rr, strokePaint);
                }
                float ping = frac01(t * 0.9f);
                float px = rcx + rr * 0.42f, py = rcy - rr * 0.28f;
                strokePaint.setStrokeWidth(dp(0.75f));
                strokePaint.setColor(withAlpha(c2, 0.45f * (1f - ping)));
                c.drawCircle(px, py, dp(1.1f + ping * 3.5f), strokePaint);
                fillPaint.setColor(withAlpha(c2, 0.72f));
                c.drawCircle(px, py, dp(1.1f), fillPaint);
                break;
            }
            case MINECRAFT_GUI: {
                int n = eco ? 3 : 6;
                for (int i = 0; i < n; i++) {
                    float prog = frac01(t * (0.10f + 0.02f * (i % 3)) + i * 0.19f);
                    float px = Math.round(w * (0.12f + ((i * 0.24f) % 0.78f)) + (float) Math.sin(t * 1.5 + i) * dp(2f));
                    float py = Math.round(h * (1.04f - prog * 1.12f));
                    float sz = dp(i % 2 == 0 ? 3.2f : 2.4f);
                    float fade = (float) Math.sin(prog * Math.PI);
                    fillPaint.setColor(i % 3 == 0 ? rgba(158, 250, 56, 0.42f * fade) : withAlpha(i % 3 == 1 ? c1 : c2, 0.42f * fade));
                    c.drawRect(px, py, px + sz, py + sz, fillPaint);
                    strokePaint.setStrokeWidth(dp(0.65f));
                    strokePaint.setColor(rgba(0, 0, 0, 0.36f * fade));
                    c.drawRect(px, py, px + sz, py + sz, strokePaint);
                }
                break;
            }
            case FROST_SLAB: {
                float shim = 0.5f + 0.5f * (float) Math.sin(t * 1.8);
                strokePaint.setStrokeWidth(dp(1.2f));
                strokePaint.setColor(withAlpha(c1, 0.20f + 0.22f * shim));
                c.drawLine(dp(12f), dp(2f), w - dp(12f), dp(2f), strokePaint);
                int n = eco ? 4 : 7;
                for (int i = 0; i < n; i++) {
                    float prog = frac01(t * (0.08f + 0.012f * (i % 3)) + i * 0.17f);
                    float px = ((i * 0.19f + prog * 0.14f) % 0.96f + 0.02f) * w;
                    float py = -dp(3f) + prog * (h + dp(8f));
                    float d = dp(1.3f + (i % 2) * 0.6f);
                    float fade = (float) Math.sin(prog * Math.PI);
                    fillPaint.setColor(rgba(230, 248, 255, 0.32f * fade));
                    iconPath.reset();
                    iconPath.moveTo(px, py - d);
                    iconPath.lineTo(px + d * 0.75f, py);
                    iconPath.lineTo(px, py + d);
                    iconPath.lineTo(px - d * 0.75f, py);
                    iconPath.close();
                    c.drawPath(iconPath, fillPaint);
                }
                break;
            }
            case CYBER_HUD: {
                if (media.playing) {
                    float sy = frac01(t * 0.38f) * (h + dp(12f)) - dp(6f);
                    fillPaint.setColor(withAlpha(c1, 0.12f));
                    c.drawRect(0f, sy - dp(5f), w, sy + dp(5f), fillPaint);
                    strokePaint.setStrokeWidth(dp(0.9f));
                    strokePaint.setColor(withAlpha(c2, 0.28f));
                    c.drawLine(0f, sy, w, sy, strokePaint);
                }
                int ticks = eco ? 3 : 5;
                for (int i = 0; i < ticks; i++) {
                    float ty = dp(8f) + i * (Math.max(dp(8f), h - dp(16f)) / ticks);
                    boolean on = Math.sin(t * 4.5 + i * 1.7) > 0.15;
                    fillPaint.setColor(on ? withAlpha(i % 2 == 0 ? c1 : c2, 0.44f) : rgba(255, 255, 255, 0.08f));
                    c.drawRect(w - dp(4f), ty, w - dp(1.5f), ty + dp(1.3f), fillPaint);
                }
                break;
            }
            case ZZZ_STREET: {
                if (media.playing) {
                    float off = (t * dp(22f)) % dp(8f);
                    strokePaint.setStrokeWidth(dp(1.8f));
                    strokePaint.setColor(withAlpha(c1, 0.16f));
                    for (float sx = -dp(8f) + off; sx < w + dp(8f); sx += dp(8f)) {
                        c.drawLine(sx + dp(2.5f), 0f, sx, dp(4.5f), strokePaint);
                    }
                    int n = eco ? 2 : 4;
                    for (int i = 0; i < n; i++) {
                        float cyc = frac01(t * 1.6f + i * 0.37f);
                        if (cyc < 0.25f) {
                            float a = 1f - cyc / 0.25f;
                            float px = w * (0.18f + ((i * 0.29f) % 0.68f));
                            float py = h * (0.25f + ((i * 0.41f) % 0.55f));
                            strokePaint.setStrokeWidth(dp(1.1f));
                            strokePaint.setColor(withAlpha(i % 2 == 0 ? c1 : c2, 0.65f * a));
                            c.drawLine(px - dp(2.8f), py + dp(1.2f), px + dp(2.8f), py - dp(1.2f), strokePaint);
                        }
                    }
                }
                break;
            }
            case HORIZON: {
                for (int i = 0; i < 4; i++) {
                    float phase = 0.5f + 0.5f * (float) Math.sin(t * 2.4 + i * 1.2);
                    float y = h * (0.64f + i * 0.08f);
                    float hw = w * (0.28f - i * 0.04f) * (0.85f + 0.25f * phase);
                    strokePaint.setStrokeWidth(dp(0.85f));
                    strokePaint.setColor(withAlpha(c1, 0.12f + 0.10f * phase));
                    c.drawLine(w * 0.5f - hw, y, w * 0.5f + hw, y, strokePaint);
                }
                int n = eco ? 3 : 5;
                for (int i = 0; i < n; i++) {
                    float prog = frac01(t * 0.11f + i * 0.21f);
                    float px = w * (0.18f + ((i * 0.22f) % 0.66f)) + (float) Math.sin(t * 1.2 + i) * dp(3f);
                    float py = h * (0.95f - prog * 0.9f);
                    fillPaint.setColor(withAlpha(c2, 0.28f * (float) Math.sin(prog * Math.PI)));
                    c.drawCircle(px, py, dp(1.15f), fillPaint);
                }
                break;
            }
            case VINYL_DECK: {
                int n = eco ? 3 : 5;
                for (int i = 0; i < n; i++) {
                    float prog = frac01(t * 0.055f + i * 0.23f);
                    float px = w * (0.15f + ((i * 0.31f) % 0.72f));
                    float py = h * (1.05f - prog * 1.12f);
                    fillPaint.setColor(withAlpha(c1, 0.22f * (float) Math.sin(prog * Math.PI)));
                    c.drawCircle(px, py, dp(0.95f), fillPaint);
                }
                break;
            }
            case BENTO: {
                int n = eco ? 3 : 6;
                for (int i = 0; i < n; i++) {
                    float px = w * (0.10f + ((i * 0.16f + 0.08f) % 0.82f)) + (float) Math.sin(t * 0.4 + i) * dp(3f);
                    float py = h * (0.20f + ((i * 0.29f + 0.12f) % 0.68f)) + (float) Math.cos(t * 0.9 + i * 1.7) * dp(3.5f);
                    float tw = 0.45f + 0.55f * (0.5f + 0.5f * (float) Math.sin(t * 2.1 + i * 1.9));
                    int col = (i % 3 == 0) ? rgba(243, 139, 168, 0.22f * tw)
                            : (i % 3 == 1) ? rgba(250, 179, 135, 0.22f * tw) : rgba(166, 227, 161, 0.22f * tw);
                    fillPaint.setColor(col);
                    c.drawCircle(px, py, dp(1.2f * tw + 0.6f), fillPaint);
                }
                break;
            }
            case LIFE_HUD: {
                int n = eco ? 3 : 6;
                for (int i = 0; i < n; i++) {
                    float prog = frac01(t * (0.09f + 0.015f * (i % 3)) + i * 0.18f);
                    float px = w * (0.12f + ((i * 0.23f) % 0.78f)) + (float) Math.sin(t * 0.9 + i) * dp(3f);
                    float py = h * (1.05f - prog * 1.12f);
                    float fade = (float) Math.sin(prog * Math.PI);
                    float dh = dp(2.4f + (i % 2) * 1.1f), dw = dh * 0.56f;
                    fillPaint.setColor(i % 2 == 0 ? rgba(71, 230, 107, 0.22f * fade) : withAlpha(c2, 0.20f * fade));
                    iconPath.reset();
                    iconPath.moveTo(px, py - dh);
                    iconPath.lineTo(px + dw, py);
                    iconPath.lineTo(px, py + dh);
                    iconPath.lineTo(px - dw, py);
                    iconPath.close();
                    c.drawPath(iconPath, fillPaint);
                }
                break;
            }
            case YT_MUSIC: {
                if (media.playing && cachedUnitGlowC1 != null) {
                    float sx = w * (0.5f + 0.35f * (float) Math.sin(t * 0.45));
                    int s = c.save();
                    glowPaint.setShader(cachedUnitGlowC1);
                    glowPaint.setAlpha(95);
                    c.translate(sx, 0f);
                    c.scale(w * 0.36f, h * 0.80f);
                    c.drawCircle(0f, 0f, 1f, glowPaint);
                    c.restoreToCount(s);
                    glowPaint.setAlpha(255);
                }
                int n = eco ? 3 : 5;
                for (int i = 0; i < n; i++) {
                    float prog = frac01(t * 0.12f + i * 0.21f);
                    float px = w * (0.12f + ((i * 0.28f) % 0.78f));
                    float py = h * (1.02f - prog * 1.08f);
                    fillPaint.setColor(withAlpha(c1, 0.28f * (float) Math.sin(prog * Math.PI)));
                    c.drawCircle(px, py, dp(1.0f), fillPaint);
                }
                break;
            }
            case HYPER_OS: {
                if (h >= dp(28f)) {
                    int segs = eco ? 10 : 16;
                    float step = w / segs;
                    float baseY = h * 0.72f;
                    float amp = dp(3.5f);
                    strokePaint.setStrokeWidth(dp(1.1f));
                    strokePaint.setColor(withAlpha(c1, 0.16f));
                    wavePath.reset();
                    wavePath.moveTo(0f, baseY + (float) Math.sin(t * 2.2) * amp);
                    for (int s = 1; s <= segs; s++) {
                        wavePath.lineTo(s * step, baseY + (float) Math.sin(s * 0.45 - t * 2.2) * amp);
                    }
                    c.drawPath(wavePath, strokePaint);
                }
                break;
            }
            case VINTAGE_DECK: {
                float glow = 0.10f + 0.06f * (0.5f + 0.5f * (float) Math.sin(t * 2.0));
                if (cachedUnitGlowC1 != null) {
                    int s = c.save();
                    glowPaint.setShader(cachedUnitGlowC1);
                    glowPaint.setAlpha(Math.round(glow * 255f));
                    c.translate(w * 0.5f, h * 0.88f);
                    c.scale(w * 0.42f, h * 0.46f);
                    c.drawCircle(0f, 0f, 1f, glowPaint);
                    c.restoreToCount(s);
                    glowPaint.setAlpha(255);
                }
                break;
            }
            case DISCORD_CLIENT: {
                if (media.playing) {
                    float p = frac01(t * 0.65f);
                    strokePaint.setStrokeWidth(dp(0.85f));
                    strokePaint.setColor(withAlpha(c2, 0.28f * (1f - p)));
                    c.drawCircle(dp(2.5f), h * 0.5f, dp(2.5f) + p * dp(14f), strokePaint);
                }
                break;
            }
            case WHATSAPP: {
                int n = eco ? 3 : 5;
                for (int i = 0; i < n; i++) {
                    float prog = frac01(t * 0.08f + i * 0.22f);
                    float px = w * (0.16f + ((i * 0.25f) % 0.72f));
                    float py = h * (0.98f - prog * 0.96f);
                    fillPaint.setColor(withAlpha(c1, 0.22f * (float) Math.sin(prog * Math.PI)));
                    c.drawCircle(px, py, dp(1.1f), fillPaint);
                }
                break;
            }
            case STEALTH: {
                float br = 0.04f + 0.04f * (0.5f + 0.5f * (float) Math.sin(t * 1.4));
                fillPaint.setColor(withAlpha(c1, br));
                c.drawCircle(dp(7f), dp(7f), dp(1.0f), fillPaint);
                fillPaint.setColor(withAlpha(c2, br));
                c.drawCircle(w - dp(7f), h - dp(7f), dp(1.0f), fillPaint);
                break;
            }
            default: { // AURORA
                int n = eco ? 3 : 6;
                for (int i = 0; i < n; i++) {
                    float prog = frac01(t * (0.07f + 0.015f * (i % 3)) + i * 0.19f);
                    float px = w * (0.12f + ((i * 0.27f + 0.15f) % 0.78f)) + (float) Math.sin(t * 0.6 + i * 2.1) * dp(4f);
                    float py = h * (1.08f - prog * 1.18f);
                    float fade = (float) Math.sin(prog * Math.PI);
                    fillPaint.setColor(withAlpha(i % 2 == 0 ? c1 : c2, 0.19f * fade));
                    c.drawCircle(px, py, dp(1.5f + (i % 3) * 0.9f), fillPaint);
                }
                break;
            }
        }
    }

    private void drawAnimatedGear(Canvas c, float gcx, float gcy, float gr, int teeth, float ph, int gc) {
        strokePaint.setColor(gc);
        fillPaint.setColor(gc);
        strokePaint.setStrokeWidth(dp(1.4f));
        c.drawCircle(gcx, gcy, gr, strokePaint);
        strokePaint.setStrokeWidth(dp(0.8f));
        c.drawCircle(gcx, gcy, gr * 0.56f, strokePaint);
        c.drawCircle(gcx, gcy, gr * 0.20f, fillPaint);
        strokePaint.setStrokeWidth(dp(1.6f));
        for (int ti = 0; ti < teeth; ti++) {
            double a = ph + ti * (2.0 * Math.PI / teeth);
            c.drawLine(
                    gcx + (float) Math.cos(a) * (gr - dp(0.7f)),
                    gcy + (float) Math.sin(a) * (gr - dp(0.7f)),
                    gcx + (float) Math.cos(a) * (gr + dp(2.3f)),
                    gcy + (float) Math.sin(a) * (gr + dp(2.3f)),
                    strokePaint
            );
        }
        strokePaint.setStrokeWidth(dp(0.75f));
        for (int sp = 0; sp < 4; sp++) {
            double a = ph + sp * (Math.PI * 0.5);
            c.drawLine(
                    gcx + (float) Math.cos(a) * (gr * 0.20f),
                    gcy + (float) Math.sin(a) * (gr * 0.20f),
                    gcx + (float) Math.cos(a) * (gr - dp(0.7f)),
                    gcy + (float) Math.sin(a) * (gr - dp(0.7f)),
                    strokePaint
            );
        }
    }

    private void drawStarburst(Canvas c, float sx, float sy, float baseLen, float t, float phaseOff, int col) {
        float pulse = 0.78f + 0.40f * (0.5f + 0.5f * (float) Math.sin(t * 2.2 + phaseOff));
        float sl = baseLen * pulse;
        float tw = sl * 0.24f;
        fillPaint.setColor(withAlpha(col, 0.66f + 0.24f * pulse));
        iconPath.reset();
        iconPath.moveTo(sx, sy - sl);
        iconPath.lineTo(sx + tw, sy - tw);
        iconPath.lineTo(sx + sl, sy);
        iconPath.lineTo(sx + tw, sy + tw);
        iconPath.lineTo(sx, sy + sl);
        iconPath.lineTo(sx - tw, sy + tw);
        iconPath.lineTo(sx - sl, sy);
        iconPath.lineTo(sx - tw, sy - tw);
        iconPath.close();
        c.drawPath(iconPath, fillPaint);
        fillPaint.setColor(rgba(255, 250, 235, 0.95f));
        c.drawCircle(sx, sy, dp(0.85f) * pulse, fillPaint);
    }

    private void drawRipples(Canvas c) {
        fillPaint.setShader(null);
        strokePaint.setShader(null);
        for (int i = 0; i < ripples.length; i++) {
            Ripple rp = ripples[i];
            if (!rp.active) continue;
            float p = clamp01(rp.age / rp.duration);
            float ease = 1f - (1f - p) * (1f - p) * (1f - p);
            float fade = (float) Math.pow(1f - p, 1.4);
            float rad = Math.max(dp(1f), rp.maxR * ease);
            fillPaint.setColor(withAlpha(rp.color, 0.16f * fade));
            c.drawCircle(rp.x, rp.y, rad, fillPaint);
            strokePaint.setStrokeWidth(dp(1.0f));
            strokePaint.setColor(rgba(255, 255, 255, 0.34f * fade));
            c.drawCircle(rp.x, rp.y, rad, strokePaint);
        }
    }

    private void drawScrubPreview(Canvas c, float w, float h, AppTheme th) {
        RectF hit;
        String label;
        float ratio;
        if (activeSlider == HIT_PROGRESS && media.connected && media.durationMs > 0L) {
            hit = rProgress;
            long pos = media.extrapolatedPositionMs();
            ratio = clamp01(pos / (float) media.durationMs);
            label = formatTime(pos);
        } else if (activeSlider == HIT_VOLUME && audioManager != null) {
            hit = rVolume;
            int curV = audioManager.getStreamVolume(AudioManager.STREAM_MUSIC);
            int maxV = Math.max(1, audioManager.getStreamMaxVolume(AudioManager.STREAM_MUSIC));
            ratio = clamp01(curV / (float) maxV);
            label = Math.round(ratio * 100f) + "%";
        } else if (activeSlider == HIT_OPACITY) {
            hit = rOpacity;
            ratio = clamp01((prefs.opacity - 0.10f) / 0.85f);
            label = Math.round(prefs.opacity * 100f) + "%";
        } else {
            return;
        }
        float bw = dp(32f);
        float bh = dp(14.5f);
        float cx = Math.max(bw * 0.5f + dp(4f), Math.min(w - bw * 0.5f - dp(4f), hit.left + hit.width() * ratio));
        float by = Math.max(dp(3f), hit.top - bh - dp(2.5f));
        tmpRect.set(cx - bw * 0.5f, by, cx + bw * 0.5f, by + bh);
        int acc = effAccent1(th);
        fillPaint.setShader(null);
        fillPaint.setColor(withAlpha(th.toastBg, 0.95f));
        c.drawRoundRect(tmpRect, dp(4.5f), dp(4.5f), fillPaint);
        strokePaint.setShader(null);
        strokePaint.setStrokeWidth(dp(0.85f));
        strokePaint.setColor(withAlpha(acc, 0.85f));
        c.drawRoundRect(tmpRect, dp(4.5f), dp(4.5f), strokePaint);
        textPaint.setTypeface(tfBold(th));
        textPaint.setTextSize(textDp(th, 7.6f));
        textPaint.setColor(Color.WHITE);
        textPaint.setTextAlign(Paint.Align.CENTER);
        Paint.FontMetrics fm = textPaint.getFontMetrics();
        c.drawText(label, cx, tmpRect.centerY() - (fm.ascent + fm.descent) * 0.5f, textPaint);
    }

    private static float frac01(float v) {
        float r = v - (float) Math.floor(v);
        return r < 0f ? r + 1f : r;
    }

    private static int stepChannel(int cur, int target, float t) {
        int diff = target - cur;
        if (diff == 0) return target;
        int delta = Math.round(diff * t);
        if (delta == 0) delta = diff > 0 ? 1 : -1;
        return cur + delta;
    }
}
