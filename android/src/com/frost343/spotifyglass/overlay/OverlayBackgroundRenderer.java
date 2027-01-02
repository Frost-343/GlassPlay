package com.frost343.spotifyglass.overlay;

import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.LinearGradient;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.RectF;
import android.graphics.Shader;
import android.os.SystemClock;

import com.frost343.spotifyglass.AppPrefs;
import com.frost343.spotifyglass.AppTheme;
import com.frost343.spotifyglass.LiquidGlassOverlayView.Mode;

import static com.frost343.spotifyglass.overlay.OverlayDrawUtils.*;

/**
 * Manages the offscreen static shell background cache (bgCacheBitmap), outer clip path,
 * theme architectural background dispatch, live theme background animations (Miku wave,
 * Clockwork meshing gears, Hazard scrolling caution tape), specular Fresnel rim, and expand sheen.
 */
public final class OverlayBackgroundRenderer {
    private final OverlayRenderContext ctx;
    private final BgClassicRenderer classic;
    private final BgStylizedRenderer stylized;
    private final BgGamingRenderer gaming;
    private final BgVocaloidRenderer vocaloid;
    private final BgDmc5Renderer dmc5;

    private Bitmap bgCacheBitmap;
    private Canvas bgCacheCanvas;
    private int bgCacheW = -1;
    private int bgCacheH = -1;
    private Mode bgCacheMode = null;
    private int bgCacheEdgeSide = -1;
    private int bgCacheC1 = 0;
    private int bgCacheC2 = 0;
    private int bgCacheAmb = 0;
    private float bgCacheOp = -1f;
    private int bgCacheTintLevel = -1;
    private int bgCacheThemeId = -1;
    private float bgCacheCardH = -1f;
    private float lastCorner = 0f;

    public OverlayBackgroundRenderer(OverlayRenderContext ctx) {
        this.ctx = ctx;
        this.classic = new BgClassicRenderer(ctx);
        this.stylized = new BgStylizedRenderer(ctx);
        this.gaming = new BgGamingRenderer(ctx);
        this.vocaloid = new BgVocaloidRenderer(ctx);
        this.dmc5 = new BgDmc5Renderer(ctx);
    }

    public void releaseBgCache() {
        if (bgCacheBitmap != null) {
            if (!bgCacheBitmap.isRecycled()) {
                bgCacheBitmap.recycle();
            }
            bgCacheBitmap = null;
            bgCacheCanvas = null;
            bgCacheW = -1;
            bgCacheH = -1;
        }
    }

    public void drawShellBackground(Canvas canvas, float w, float h, int iw, int ih, AppTheme th, int c1, int c2) {
        final float op = ctx.prefs.opacity;
        final int tintLevel = (ctx.tintFactor() > 0.001f) ? ctx.prefs.tintLevel : AppPrefs.TINT_OFF;
        final Mode mode = ctx.mode;
        final Paint fillPaint = ctx.fillPaint;
        final Paint strokePaint = ctx.strokePaint;
        final Path clipPath = ctx.clipPath;
        final RectF outerRect = ctx.outerRect;
        final RectF innerRect = ctx.innerRect;
        final float[] edgeRadii = ctx.edgeRadii;

        ctx.shaders.ensureShaders(ctx, w, h, op, th);

        float corner;
        if (mode == Mode.EDGE_TAB) {
            corner = ctx.dp(5f);
        } else if (mode == Mode.PILL) {
            corner = Math.min(h * 0.5f, ctx.dp(th.pillRadiusDp));
        } else {
            corner = Math.min(Math.min(w, h) * 0.28f, ctx.dp(th.cardRadiusDp));
        }
        lastCorner = corner;

        outerRect.set(ctx.dp(0.8f), ctx.dp(0.8f), w - ctx.dp(0.8f), h - ctx.dp(0.8f));
        innerRect.set(ctx.dp(1.6f), ctx.dp(1.6f), w - ctx.dp(1.6f), h - ctx.dp(1.6f));

        // Shell clip
        clipPath.reset();
        if (mode == Mode.EDGE_TAB) {
            float er = ctx.dp(6f);
            if (ctx.prefs.edgeSide == AppPrefs.EDGE_LEFT) {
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

        // Rebuild offscreen static shell background only when size/mode/theme/color/opacity/tint change
        float cardHDp = ctx.prefs.cardHeightDp;
        int curAmb = ctx.curAmbient;
        boolean bgDirty = (bgCacheBitmap == null || bgCacheBitmap.isRecycled()
                || iw != bgCacheW || ih != bgCacheH
                || mode != bgCacheMode || ctx.prefs.edgeSide != bgCacheEdgeSide
                || c1 != bgCacheC1 || c2 != bgCacheC2 || curAmb != bgCacheAmb
                || Math.abs(op - bgCacheOp) >= 0.005f
                || tintLevel != bgCacheTintLevel || th.id != bgCacheThemeId
                || Math.abs(cardHDp - bgCacheCardH) >= 0.5f);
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
            bgCacheEdgeSide = ctx.prefs.edgeSide;
            bgCacheC1 = c1;
            bgCacheC2 = c2;
            bgCacheAmb = curAmb;
            bgCacheOp = op;
            bgCacheTintLevel = tintLevel;
            bgCacheThemeId = th.id;
            bgCacheCardH = cardHDp;

            Canvas bgCanvas = bgCacheCanvas;
            int bgSave = bgCanvas.save();
            bgCanvas.clipPath(clipPath);

            // 1. Base crystal fill (fully re-tinted when cover tint is active)
            fillPaint.setShader(null);
            fillPaint.setStyle(Paint.Style.FILL);
            float baseAlpha = Math.max(th.baseAlphaMin, Math.min(th.baseAlphaMax, op * th.baseAlphaScale + th.baseAlphaBias));
            fillPaint.setColor(withAlpha(ctx.effBaseRgb(th), baseAlpha));
            bgCanvas.drawRect(outerRect, fillPaint);

            // 2. Cached theme/cover refraction gradient + aurora
            if (ctx.shaders.cachedBgTint != null) {
                fillPaint.setShader(ctx.shaders.cachedBgTint);
                bgCanvas.drawRect(outerRect, fillPaint);
            }
            if (ctx.shaders.cachedAurora1 != null) {
                fillPaint.setShader(ctx.shaders.cachedAurora1);
                bgCanvas.drawRect(outerRect, fillPaint);
            }
            if (ctx.shaders.cachedAurora2 != null) {
                fillPaint.setShader(ctx.shaders.cachedAurora2);
                bgCanvas.drawRect(outerRect, fillPaint);
            }
            fillPaint.setShader(null);

            // 2b. Theme-specific architectural decorations
            if (mode != Mode.EDGE_TAB) {
                float opNorm = clamp01((op - 0.10f) / 0.85f);
                float washOp = lerp(0.24f, 1.10f, opNorm);
                float glowOp = lerp(0.42f, 1.08f, opNorm);
                float panelOp = lerp(0.32f, 1.05f, opNorm);
                float texOp = lerp(0.55f, 1.00f, opNorm);

                if (!classic.draw(bgCanvas, w, h, corner, th, c1, c2, opNorm, washOp, glowOp, panelOp, texOp)) {
                    if (!stylized.draw(bgCanvas, w, h, corner, th, c1, c2, opNorm, washOp, glowOp, panelOp, texOp)) {
                        if (!gaming.draw(bgCanvas, w, h, corner, th, c1, c2, opNorm, washOp, glowOp, panelOp, texOp)) {
                            if (!vocaloid.draw(bgCanvas, w, h, corner, th, c1, c2, opNorm, washOp, glowOp, panelOp, texOp)) {
                                dmc5.draw(bgCanvas, w, h, corner, th, c1, c2, opNorm, washOp, glowOp, panelOp, texOp);
                            }
                        }
                    }
                }
            }

            bgCanvas.restoreToCount(bgSave);
            fillPaint.setShader(null);
            strokePaint.setShader(null);
            fillPaint.setAlpha(255);
            strokePaint.setAlpha(255);
        }

        if (bgCacheBitmap != null && !bgCacheBitmap.isRecycled()) {
            canvas.drawBitmap(bgCacheBitmap, 0f, 0f, null);
        }
    }

    /**
     * Live animated theme details drawn inside the shell clip (kept outside static bgCacheBitmap).
     */
    public void drawLiveBackgroundAnimations(Canvas canvas, float w, float h, AppTheme th, int c1, int c2) {
        if (ctx.mode == Mode.EDGE_TAB) return;
        final Paint fillPaint = ctx.fillPaint;
        final Paint strokePaint = ctx.strokePaint;
        final Path wavePath = ctx.wavePath;
        final float opNorm = clamp01((ctx.prefs.opacity - 0.10f) / 0.85f);
        final float texOp = lerp(0.55f, 1.00f, opNorm);
        final float tSec = ctx.media.playing
                ? ((SystemClock.elapsedRealtime() - ctx.animStartMs) * 0.001f)
                : 0f;

        if (th.bg == AppTheme.BgStyle.SILVER_FILIGREE) {
            // Animated meshing Victorian clockwork gears (bounded cleanly inside rounded corners — zero GPU clipPath!)
            float anchorH = (ctx.mode == Mode.PILL) ? h : ctx.cardHPx();
            float r1 = (ctx.mode == Mode.PILL) ? Math.min(ctx.dp(8.5f), h * 0.28f) : ctx.dp(11.5f);
            float r2 = r1 * 0.66f;
            float[][] gears = new float[][]{
                    {w - r1 - ctx.dp(6.5f), anchorH - r1 - ctx.dp(4.5f), r1, 10f, 1f},
                    {w - r1 * 2.4f - ctx.dp(8.0f), anchorH - r2 - ctx.dp(3.5f), r2, 8f, -1.25f}
            };
            strokePaint.setShader(null);
            fillPaint.setShader(null);
            for (int gi = 0; gi < gears.length; gi++) {
                float gcx = gears[gi][0];
                float gcy = gears[gi][1];
                float gr = gears[gi][2];
                int teeth = (int) gears[gi][3];
                double rot = tSec * 0.45 * gears[gi][4];
                int gc = (gi == 0)
                        ? ctx.retintColor(rgba(219, 230, 245, 0.12f * texOp), withAlpha(c1, 0.15f * texOp), 0.85f)
                        : withAlpha(c2, 0.14f * texOp);
                strokePaint.setColor(gc);
                fillPaint.setColor(gc);
                strokePaint.setStrokeWidth(ctx.dp(1.45f));
                canvas.drawCircle(gcx, gcy, gr, strokePaint);
                strokePaint.setStrokeWidth(ctx.dp(0.8f));
                canvas.drawCircle(gcx, gcy, gr * 0.56f, strokePaint);
                canvas.drawCircle(gcx, gcy, gr * 0.20f, fillPaint);
                // 4 rotating spokes
                for (int sp = 0; sp < 4; sp++) {
                    double a = rot + sp * (Math.PI * 0.5);
                    canvas.drawLine(
                            gcx + (float) Math.cos(a) * (gr * 0.20f),
                            gcy + (float) Math.sin(a) * (gr * 0.20f),
                            gcx + (float) Math.cos(a) * (gr * 0.56f),
                            gcy + (float) Math.sin(a) * (gr * 0.56f),
                            strokePaint
                    );
                }
                strokePaint.setStrokeWidth(ctx.dp(1.7f));
                for (int t = 0; t < teeth; t++) {
                    double a = rot + t * (2.0 * Math.PI / teeth);
                    canvas.drawLine(
                            gcx + (float) Math.cos(a) * (gr - ctx.dp(0.8f)),
                            gcy + (float) Math.sin(a) * (gr - ctx.dp(0.8f)),
                            gcx + (float) Math.cos(a) * (gr + ctx.dp(2.4f)),
                            gcy + (float) Math.sin(a) * (gr + ctx.dp(2.4f)),
                            strokePaint
                    );
                }
            }
        } else if (th.bg == AppTheme.BgStyle.ZZZ_STREET) {
            // Scrolling top hazard caution-tape stripes (bounded inside rounded corners — zero GPU clipPath!)
            fillPaint.setShader(null);
            strokePaint.setShader(null);
            float insetX = Math.max(ctx.dp(6f), lastCorner * 0.56f);
            float barL = insetX;
            float barR = w - insetX;
            if (barR > barL + ctx.dp(8f)) {
                int sc = canvas.save();
                canvas.clipRect(barL, ctx.dp(0.8f), barR, ctx.dp(5.8f));
                fillPaint.setColor(rgba(8, 8, 10, Math.min(0.92f, 0.90f * lerp(0.55f, 1.0f, opNorm))));
                canvas.drawRect(barL, ctx.dp(0.8f), barR, ctx.dp(4.6f), fillPaint);
                float period = ctx.dp(8f);
                float shift = (tSec * ctx.dp(14f)) % period;
                strokePaint.setStrokeWidth(ctx.dp(2.5f));
                strokePaint.setColor(withAlpha(c1, 0.86f));
                for (float tx = barL - period + shift; tx < barR + period; tx += period) {
                    canvas.drawLine(tx + ctx.dp(3f), ctx.dp(0.8f), tx, ctx.dp(4.6f), strokePaint);
                }
                fillPaint.setColor(withAlpha(c2, 0.94f));
                canvas.drawRect(barL, ctx.dp(4.6f), barR, ctx.dp(5.6f), fillPaint);
                canvas.restoreToCount(sc);
            }

            if (ctx.mode == Mode.CARD) {
                float blink = ctx.media.playing ? (0.45f + 0.55f * (0.5f + 0.5f * (float) Math.sin(tSec * 4.8f))) : 0.70f;
                float rx = w - ctx.dp(63f);
                float ry = ctx.cardPlaqueTopPx() + ctx.dp(5.2f);
                fillPaint.setColor(withAlpha(c2, 0.28f * blink));
                canvas.drawCircle(rx, ry, ctx.dp(3.0f), fillPaint);
                fillPaint.setColor(withAlpha(c2, 0.98f * blink));
                canvas.drawCircle(rx, ry, ctx.dp(1.45f), fillPaint);
            }
        } else if (th.bg == AppTheme.BgStyle.VOCALOID_STAGE && ctx.mode != Mode.PILL) {
            // Subtle animated Vocaloid synth pitch wave across the mid-stage + twinkling 4-point sparkles
            float waveY = ctx.cardProgressCenterYPx() + ctx.dp(9.5f);
            float amp = ctx.media.playing ? ctx.dp(2.6f) : ctx.dp(1.2f);
            float phase = tSec * 2.6f;
            strokePaint.setShader(null);
            strokePaint.setStrokeWidth(ctx.dp(0.95f));
            strokePaint.setColor(withAlpha(c1, 0.24f * texOp));
            wavePath.reset();
            float step = ctx.dp(6f);
            for (float x = ctx.dp(8f); x <= w - ctx.dp(8f); x += step) {
                float u = (x - ctx.dp(8f)) / Math.max(1f, w - ctx.dp(16f));
                float env = (float) Math.sin(u * Math.PI);
                float y = waveY + amp * env * (float) Math.sin(u * 14f - phase);
                if (x <= ctx.dp(8.1f)) wavePath.moveTo(x, y);
                else wavePath.lineTo(x, y);
            }
            canvas.drawPath(wavePath, strokePaint);

            // Two subtle twinkling 4-point concert sparkles
            float[][] sparks = new float[][]{
                    {w - ctx.dp(14f), ctx.cardProgressCenterYPx() + ctx.dp(9.5f), ctx.dp(2.6f)},
                    {w - ctx.dp(62f), ctx.cardPlaqueTopPx() + ctx.dp(18f), ctx.dp(2.2f)}
            };
            for (int i = 0; i < sparks.length; i++) {
                float twk = ctx.media.playing ? (0.55f + 0.45f * (float) Math.sin(tSec * 3.8f + i * 2.1f)) : 0.75f;
                float sx = sparks[i][0], sy = sparks[i][1], sl = sparks[i][2], tw = sl * 0.26f;
                fillPaint.setShader(null);
                fillPaint.setColor(withAlpha(i == 0 ? c2 : c1, 0.85f * twk));
                ctx.iconPath.reset();
                ctx.iconPath.moveTo(sx, sy - sl);
                ctx.iconPath.lineTo(sx + tw, sy - tw);
                ctx.iconPath.lineTo(sx + sl, sy);
                ctx.iconPath.lineTo(sx + tw, sy + tw);
                ctx.iconPath.lineTo(sx, sy + sl);
                ctx.iconPath.lineTo(sx - tw, sy + tw);
                ctx.iconPath.lineTo(sx - sl, sy);
                ctx.iconPath.lineTo(sx - tw, sy - tw);
                ctx.iconPath.close();
                canvas.drawPath(ctx.iconPath, fillPaint);
            }
        }
    }

    public void drawRimAndSheen(Canvas canvas, float w, float h, AppTheme th, int c1, int c2) {
        final Paint strokePaint = ctx.strokePaint;
        final Path clipPath = ctx.clipPath;
        final RectF outerRect = ctx.outerRect;
        final boolean isEdge = (ctx.mode == Mode.EDGE_TAB);

        // 5. Inner optical bevel + cached Dual-Corner Specular Fresnel Rim
        //    Use fast analytical drawRoundRect (avoids Path tessellation on Mali GPU)
        strokePaint.setShader(null);
        strokePaint.setStrokeWidth(ctx.dp(0.75f));
        strokePaint.setColor(ctx.effRimBevel(th));
        if (isEdge) canvas.drawPath(clipPath, strokePaint);
        else canvas.drawRoundRect(outerRect, lastCorner, lastCorner, strokePaint);

        strokePaint.setStrokeWidth(ctx.dp(th.bg == AppTheme.BgStyle.STEALTH ? 0.9f : 1.25f));
        strokePaint.setShader(ctx.shaders.cachedRim);
        if (isEdge) canvas.drawPath(clipPath, strokePaint);
        else canvas.drawRoundRect(outerRect, lastCorner, lastCorner, strokePaint);

        // 5b. Cyberpunk HUD / DMC5 / Vocaloid Corner Rim Accents
        if (ctx.mode != Mode.EDGE_TAB) {
            if (th.bg == AppTheme.BgStyle.CYBER_HUD) {
                float arm = ctx.dp(9f);
                float pad = ctx.dp(1.5f);
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(ctx.dp(1.6f));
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
            } else if (th.bg == AppTheme.BgStyle.YAMATO_RIFT) {
                // Vergil antique gold corner clasps & spectral slash corners
                float arm = ctx.dp(7.5f);
                float pad = ctx.dp(1.6f);
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(ctx.dp(1.4f));
                strokePaint.setColor(rgba(235, 201, 112, 0.90f));
                canvas.drawLine(pad, pad + arm, pad, pad, strokePaint);
                canvas.drawLine(pad, pad, pad + arm, pad, strokePaint);
                canvas.drawLine(w - pad - arm, h - pad, w - pad, h - pad, strokePaint);
                canvas.drawLine(w - pad, h - pad, w - pad, h - pad - arm, strokePaint);
                strokePaint.setColor(withAlpha(c1, 0.92f));
                canvas.drawLine(w - pad - arm, pad, w - pad, pad, strokePaint);
                canvas.drawLine(w - pad, pad, w - pad, pad + arm, strokePaint);
                strokePaint.setColor(withAlpha(c2, 0.92f));
                canvas.drawLine(pad, h - pad - arm, pad, h - pad, strokePaint);
                canvas.drawLine(pad, h - pad, pad + arm, h - pad, strokePaint);
            } else if (th.bg == AppTheme.BgStyle.REBELLION_HELL) {
                // Dante brushed gunmetal & crimson-magma corner bevel brackets
                float arm = ctx.dp(7.5f);
                float pad = ctx.dp(1.6f);
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(ctx.dp(1.45f));
                strokePaint.setColor(rgba(200, 205, 214, 0.84f));
                canvas.drawLine(pad, pad + arm, pad, pad, strokePaint);
                canvas.drawLine(pad, pad, pad + arm, pad, strokePaint);
                canvas.drawLine(w - pad - arm, pad, w - pad, pad, strokePaint);
                canvas.drawLine(w - pad, pad, w - pad, pad + arm, strokePaint);
                strokePaint.setColor(withAlpha(c2, 0.92f));
                canvas.drawLine(pad, h - pad - arm, pad, h - pad, strokePaint);
                canvas.drawLine(pad, h - pad, pad + arm, h - pad, strokePaint);
                canvas.drawLine(w - pad - arm, h - pad, w - pad, h - pad, strokePaint);
                canvas.drawLine(w - pad, h - pad, w - pad, h - pad - arm, strokePaint);
            } else if (th.bg == AppTheme.BgStyle.NERU_PHONE) {
                // Neru Keitai amber/yellow corner bumper ticks
                float arm = ctx.dp(6.5f);
                float pad = ctx.dp(1.6f);
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(ctx.dp(1.5f));
                strokePaint.setColor(withAlpha(c1, 0.92f));
                canvas.drawLine(pad, pad + arm, pad, pad, strokePaint);
                canvas.drawLine(pad, pad, pad + arm, pad, strokePaint);
                canvas.drawLine(w - pad - arm, h - pad, w - pad, h - pad, strokePaint);
                canvas.drawLine(w - pad, h - pad, w - pad, h - pad - arm, strokePaint);
            }
        }

        // 6. Diagonal perimeter sheen sweep on expand
        if (ctx.sheenProgress >= 0f && ctx.sheenProgress <= 1f) {
            float sx = -w * 0.35f + ctx.sheenProgress * w * 1.7f;
            strokePaint.setStrokeWidth(ctx.dp(1.5f));
            strokePaint.setShader(new LinearGradient(
                    sx - ctx.dp(28f), 0f, sx + ctx.dp(28f), h * 0.7f,
                    new int[]{Color.TRANSPARENT, rgba(255, 255, 255, 0.95f * (1f - ctx.sheenProgress * 0.4f)), Color.TRANSPARENT},
                    null, Shader.TileMode.CLAMP
            ));
            if (isEdge) canvas.drawPath(clipPath, strokePaint);
            else canvas.drawRoundRect(outerRect, lastCorner, lastCorner, strokePaint);
        }
        strokePaint.setShader(null);
    }
}
