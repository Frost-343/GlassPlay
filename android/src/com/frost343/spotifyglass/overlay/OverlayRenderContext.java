package com.frost343.spotifyglass.overlay;

import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.RectF;
import android.graphics.Typeface;
import android.media.AudioManager;
import android.os.SystemClock;
import android.text.TextPaint;

import com.frost343.spotifyglass.AppPrefs;
import com.frost343.spotifyglass.AppTheme;
import com.frost343.spotifyglass.ColorExtractor;
import com.frost343.spotifyglass.LiquidGlassOverlayView.Mode;
import com.frost343.spotifyglass.MediaState;
import com.frost343.spotifyglass.R;

import static com.frost343.spotifyglass.overlay.OverlayDrawUtils.*;

/**
 * Shared zero-allocation rendering state, reusable Paint/Path/RectF pools,
 * responsive 2D Card geometry, full-theme cover re-tinting helpers, hit-testing geometry,
 * and cached fonts for the modular overlay renderers.
 */
public final class OverlayRenderContext {
    public static final String VERSION_WATERMARK = "Frost_343 · v1.9.0";

    private static final Typeface TF_BOLD = Typeface.create(Typeface.DEFAULT, Typeface.BOLD);

    public final AppPrefs prefs;
    public final AudioManager audioManager;
    public final float density;
    public final Context appCtx;
    private final Runnable ensureTickerCallback;

    // Live UI & animation state synced by LiquidGlassOverlayView
    public MediaState media = MediaState.idle();
    public Mode mode = Mode.PILL;
    public boolean ghostMode = false;
    public int curAccent1 = ColorExtractor.DEFAULT_ACCENT1;
    public int curAccent2 = ColorExtractor.DEFAULT_ACCENT2;
    public int curAmbient = ColorExtractor.DEFAULT_AMBIENT;
    public boolean isAchromatic = false;
    public float sheenProgress = -1f;
    public float expandAlpha = 1f;
    public String toastText = null;
    public long toastStartMs = 0L;
    public long animStartMs = SystemClock.elapsedRealtime();
    public long marqueeStartMs = SystemClock.elapsedRealtime();
    public boolean marqueeNeeded = false;
    public boolean marqueeScrollingNow = false;

    // Cached fonts
    private Typeface tfMcRegular;
    private Typeface tfMcBold;
    private boolean mcFontAttempted = false;

    // Reusable paints & paths (zero allocations per frame)
    public final Paint fillPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    public final Paint strokePaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    public final Paint artPaint = new Paint(Paint.ANTI_ALIAS_FLAG | Paint.FILTER_BITMAP_FLAG);
    public final TextPaint textPaint = new TextPaint(Paint.ANTI_ALIAS_FLAG);
    public final Path clipPath = new Path();
    public final Path iconPath = new Path();
    public final Path wavePath = new Path();
    public final RectF outerRect = new RectF();
    public final RectF innerRect = new RectF();
    public final RectF tmpRect = new RectF();
    public final float[] edgeRadii = new float[8];

    // Hit rects (in px)
    public final RectF rArt = new RectF();
    public final RectF rTitle = new RectF();
    public final RectF rGhost = new RectF();
    public final RectF rSettings = new RectF();
    public final RectF rProgress = new RectF();
    public final RectF rOpenSpotify = new RectF();
    public final RectF rPrev = new RectF();
    public final RectF rPlay = new RectF();
    public final RectF rNext = new RectF();
    public final RectF rMute = new RectF();
    public final RectF rVolume = new RectF();
    public final RectF rPillPlay = new RectF();
    public final RectF rPillNext = new RectF();
    public final RectF rResizeCorner = new RectF();

    public final OverlayShaderCache shaders = new OverlayShaderCache();

    public OverlayRenderContext(Context ctx, AppPrefs prefs, AudioManager audioManager, Runnable ensureTickerCallback) {
        this.appCtx = ctx.getApplicationContext();
        this.prefs = prefs;
        this.audioManager = audioManager;
        this.density = ctx.getResources().getDisplayMetrics().density;
        this.ensureTickerCallback = ensureTickerCallback;

        strokePaint.setStyle(Paint.Style.STROKE);
        strokePaint.setStrokeCap(Paint.Cap.ROUND);
        strokePaint.setStrokeJoin(Paint.Join.ROUND);
    }

    public float dp(float v) {
        return v * density;
    }

    public void ensureTicker() {
        if (ensureTickerCallback != null) {
            ensureTickerCallback.run();
        }
    }

    // -------------------------------------------------------------------------
    // Responsive 2D Card geometry (anchored to prefs.cardWidthDp / cardHeightDp)
    // -------------------------------------------------------------------------
    public float cardHPx() {
        return dp(prefs.cardHeightDp);
    }

    public float cardArtSizePx() {
        float extraH = Math.max(0f, prefs.cardHeightDp - AppPrefs.DEFAULT_CARD_H_DP);
        return dp(Math.min(52f, 38f + extraH * 0.30f));
    }

    public float cardDockBottomPx() {
        return cardHPx() - dp(5f);
    }

    public float cardDockTopPx() {
        return cardDockBottomPx() - dp(32f);
    }

    public float cardPlaqueTopPx() {
        return dp(10f);
    }

    public float cardPlaqueBottomPx() {
        return dp(10f) + Math.max(dp(37f), cardArtSizePx() - dp(1f));
    }

    public float cardPlaqueLeftPx(AppTheme th) {
        float base = dp(10f) + cardArtSizePx() + dp(4f);
        if (th.art == AppTheme.ArtStyle.TWIN_DRILLS) {
            return base + dp(8.5f);
        }
        if (th.art == AppTheme.ArtStyle.TWIN_RIBBON) {
            return base + dp(4.5f);
        }
        if (th.art == AppTheme.ArtStyle.SIDE_PONYTAIL) {
            return base + dp(2.5f);
        }
        return base;
    }

    public float cardProgressCenterYPx() {
        float topAreaBot = Math.max(cardPlaqueBottomPx(), dp(10f) + cardArtSizePx()) + dp(4.5f);
        float botAreaTop = cardDockTopPx() - dp(9.5f);
        return Math.max(topAreaBot + dp(4.5f), (topAreaBot + botAreaTop) * 0.5f);
    }

    // -------------------------------------------------------------------------
    // Full-theme cover re-tinting helpers (zero per-frame allocations)
    // -------------------------------------------------------------------------
    public float tintFactor() {
        if (prefs.tintLevel == AppPrefs.TINT_OFF || !media.connected) {
            return 0f;
        }
        return prefs.tintBlend();
    }

    // Cached effective accents (avoid redundant HSL math per draw call)
    private int cacheAccThemeId = -1;
    private int cacheAccRaw1 = 0;
    private int cacheAccRaw2 = 0;
    private int cacheAccTintLvl = -1;
    private boolean cacheAccConn = false;
    private int cacheEff1 = 0;
    private int cacheEff2 = 0;

    private void ensureAccentCache(AppTheme th) {
        int lvl = prefs.tintLevel;
        boolean conn = media.connected;
        if (th.id == cacheAccThemeId && curAccent1 == cacheAccRaw1 && curAccent2 == cacheAccRaw2
                && lvl == cacheAccTintLvl && conn == cacheAccConn) {
            return;
        }
        cacheAccThemeId = th.id;
        cacheAccRaw1 = curAccent1;
        cacheAccRaw2 = curAccent2;
        cacheAccTintLvl = lvl;
        cacheAccConn = conn;
        float t = tintFactor();
        if (t <= 0.001f) {
            cacheEff1 = th.accent1;
            cacheEff2 = th.accent2;
        } else {
            cacheEff1 = lerpColor(th.accent1, ColorExtractor.adaptForSurface(curAccent1, th.isLight), t);
            cacheEff2 = lerpColor(th.accent2, ColorExtractor.adaptForSurface(curAccent2, th.isLight), t);
        }
    }

    public int effAccent1(AppTheme th) {
        ensureAccentCache(th);
        return cacheEff1;
    }

    public int effAccent2(AppTheme th) {
        ensureAccentCache(th);
        return cacheEff2;
    }

    public float effTintScale(AppTheme th) {
        float t = tintFactor();
        if (t <= 0.001f) return th.tintScale;
        return Math.max(th.tintScale, lerp(th.tintScale, 0.92f, t));
    }

    public int effBaseRgb(AppTheme th) {
        float t = tintFactor();
        if (t <= 0.001f) return th.baseRgb;
        int amb = ColorExtractor.adaptAmbient(curAmbient, th.isLight);
        int c1 = effAccent1(th);
        int c2 = effAccent2(th);
        int mixAcc = lerpColor(c1, c2, 0.30f);
        if (th.isLight) {
            int tintedBase = lerpColor(amb, mixAcc, isAchromatic ? 0.04f : 0.14f);
            return lerpColor(th.baseRgb, tintedBase, t * 0.88f);
        } else {
            // Use OKLCH-adapted ambient cover tone directly (no double-darkening) while keeping OLED deep
            float baseL = (Color.red(th.baseRgb) + Color.green(th.baseRgb) + Color.blue(th.baseRgb)) / (3f * 255f);
            int richAmb = lerpColor(amb, mixAcc, isAchromatic ? 0.05f : 0.18f);
            if (baseL < 0.03f) {
                richAmb = lerpColor(Color.rgb(6, 7, 10), richAmb, 0.42f);
            }
            return lerpColor(th.baseRgb, richAmb, t * 0.90f);
        }
    }

    public int effSurfaceBg(AppTheme th) {
        float t = tintFactor();
        if (t <= 0.001f) return th.surfaceBg;
        int a = Color.alpha(th.surfaceBg);
        int c1 = effAccent1(th);
        int rgb = th.isLight
                ? lerpColor(Color.rgb(255, 255, 255), c1, 0.12f * t)
                : lerpColor(th.surfaceBg, lerpColor(Color.rgb(20, 22, 28), c1, 0.28f), t * 0.82f);
        return Color.argb(a, Color.red(rgb), Color.green(rgb), Color.blue(rgb));
    }

    public int effSurfaceBd(AppTheme th) {
        float t = tintFactor();
        if (t <= 0.001f) return th.surfaceBd;
        int a = Color.alpha(th.surfaceBd);
        int rgb = lerpColor(th.surfaceBd, effAccent1(th), t * 0.78f);
        return Color.argb(a, Color.red(rgb), Color.green(rgb), Color.blue(rgb));
    }

    public int effDivider(AppTheme th) {
        float t = tintFactor();
        if (t <= 0.001f) return th.divider;
        int a = Color.alpha(th.divider);
        int rgb = lerpColor(th.divider, effAccent1(th), t * 0.80f);
        return Color.argb(a, Color.red(rgb), Color.green(rgb), Color.blue(rgb));
    }

    public int effRailBg(AppTheme th) {
        float t = tintFactor();
        if (t <= 0.001f) return th.railBg;
        int a = Color.alpha(th.railBg);
        int c1 = effAccent1(th);
        int target = th.isLight
                ? lerpColor(Color.rgb(30, 42, 60), c1, 0.35f)
                : lerpColor(Color.rgb(36, 40, 50), c1, 0.26f);
        int rgb = lerpColor(th.railBg, target, t * 0.75f);
        return Color.argb(a, Color.red(rgb), Color.green(rgb), Color.blue(rgb));
    }

    public int effRailFg(AppTheme th) {
        float t = tintFactor();
        if (t <= 0.001f) return th.railFg;
        int a = Color.alpha(th.railFg);
        int rgb = lerpColor(th.railFg, effAccent1(th), t);
        return Color.argb(a, Color.red(rgb), Color.green(rgb), Color.blue(rgb));
    }

    public int effThumb(AppTheme th) {
        float t = tintFactor();
        if (t <= 0.001f) return th.thumb;
        int c2 = effAccent2(th);
        int target = th.isLight ? effAccent1(th) : lerpColor(Color.WHITE, c2, 0.45f);
        return lerpColor(th.thumb, target, t * 0.85f);
    }

    public int effRimBevel(AppTheme th) {
        float t = tintFactor();
        if (t <= 0.001f) return th.rimBevel;
        int a = Color.alpha(th.rimBevel);
        int rgb = lerpColor(th.rimBevel, effAccent1(th), t * 0.65f);
        return Color.argb(a, Color.red(rgb), Color.green(rgb), Color.blue(rgb));
    }

    public int effRimMidHi(AppTheme th) {
        float t = tintFactor();
        if (t <= 0.001f) return th.rimMidHi;
        int a = Color.alpha(th.rimMidHi);
        int rgb = lerpColor(th.rimMidHi, effAccent1(th), t * 0.90f);
        return Color.argb(a, Color.red(rgb), Color.green(rgb), Color.blue(rgb));
    }

    public int effRimMidLo(AppTheme th) {
        float t = tintFactor();
        if (t <= 0.001f) return th.rimMidLo;
        int a = Color.alpha(th.rimMidLo);
        int rgb = lerpColor(th.rimMidLo, effAccent2(th), t * 0.90f);
        return Color.argb(a, Color.red(rgb), Color.green(rgb), Color.blue(rgb));
    }

    public int effWmCol(AppTheme th) {
        float t = tintFactor();
        if (t <= 0.001f) return th.wmCol;
        int a = Color.alpha(th.wmCol);
        int rgb = lerpColor(th.wmCol, effAccent1(th), t * 0.60f);
        return Color.argb(a, Color.red(rgb), Color.green(rgb), Color.blue(rgb));
    }

    public int effToastBg(AppTheme th) {
        float t = tintFactor();
        if (t <= 0.001f) return th.toastBg;
        int a = Color.alpha(th.toastBg);
        int darkTinted = lerpColor(Color.rgb(14, 16, 24), effAccent1(th), 0.22f);
        int rgb = lerpColor(th.toastBg, darkTinted, t * 0.80f);
        return Color.argb(a, Color.red(rgb), Color.green(rgb), Color.blue(rgb));
    }

    /**
     * Re-tints any hardcoded theme panel/decoration color when cover tint is active.
     */
    public int retintColor(int orig, int targetAcc, float strength) {
        float t = tintFactor();
        if (t <= 0.001f) return orig;
        int a = Color.alpha(orig);
        int rgb = lerpColor(orig, targetAcc, t * strength);
        return Color.argb(a, Color.red(rgb), Color.green(rgb), Color.blue(rgb));
    }

    public Paint fillPaintWith(int color) {
        fillPaint.setShader(null);
        fillPaint.setColor(color);
        return fillPaint;
    }

    public void drawTri(Canvas c, float x1, float y1, float x2, float y2, float x3, float y3, int col) {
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

    public Typeface tfRegular(AppTheme th) {
        if (th.id == AppTheme.MINECRAFT) {
            ensureMcFonts();
            if (tfMcRegular != null) return tfMcRegular;
        }
        return Typeface.DEFAULT;
    }

    public Typeface tfBold(AppTheme th) {
        if (th.id == AppTheme.MINECRAFT) {
            ensureMcFonts();
            if (tfMcBold != null) return tfMcBold;
        }
        return TF_BOLD;
    }

    public float textDp(AppTheme th, float dpVal) {
        return dp(th.id == AppTheme.MINECRAFT ? dpVal * 0.86f : dpVal);
    }
}
