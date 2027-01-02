package com.frost343.spotifyglass.overlay;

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
import com.frost343.spotifyglass.MediaState;

import static com.frost343.spotifyglass.overlay.OverlayDrawUtils.*;

/**
 * Renders all 22 theme-specific Card progress bars and Pill mini progress bars
 * with cached progress shaders.
 */
final class OverlayProgressRenderer {
    private final OverlayRenderContext ctx;
    private final OverlayWarpProgressRenderer warpRenderer;

    private Shader cachedProgShader;
    private float cachedProgW = -1f;
    private int cachedProgStart = 0;
    private int cachedProgEnd = 0;
    private AppTheme.ProgressStyle cachedProgStyle = null;

    // Dedicated zero-allocation cache for Pill mini progress bar gradient
    private Shader cachedPillShader;
    private float cachedPillL = -1f;
    private float cachedPillW = -1f;
    private int cachedPillStart = 0;
    private int cachedPillEnd = 0;

    private Shader getPillGradient(float left, float fw, int startCol, int endCol) {
        if (cachedPillShader == null
                || Math.abs(left - cachedPillL) > 0.5f
                || Math.abs(fw - cachedPillW) > 1.5f
                || startCol != cachedPillStart
                || endCol != cachedPillEnd) {
            cachedPillL = left;
            cachedPillW = fw;
            cachedPillStart = startCol;
            cachedPillEnd = endCol;
            cachedPillShader = new LinearGradient(left, 0f, left + fw, 0f, startCol, endCol, Shader.TileMode.CLAMP);
        }
        return cachedPillShader;
    }

    OverlayProgressRenderer(OverlayRenderContext ctx) {
        this.ctx = ctx;
        this.warpRenderer = new OverlayWarpProgressRenderer(ctx);
    }

    private float dp(float v) { return ctx.dp(v); }
    private Paint fillPaintWith(int col) { return ctx.fillPaintWith(col); }
    private void drawTri(Canvas c, float x1, float y1, float x2, float y2, float x3, float y3, int col) {
        ctx.drawTri(c, x1, y1, x2, y2, x3, y3, col);
    }

    void drawProgressBar(Canvas c, AppTheme th, int c1, int c2, float ratio, float rcy) {
        final Paint fillPaint = ctx.fillPaint;
        final Paint strokePaint = ctx.strokePaint;
        final RectF tmpRect = ctx.tmpRect;
        final RectF rProgress = ctx.rProgress;
        final Path iconPath = ctx.iconPath;
        final Path wavePath = ctx.wavePath;
        final MediaState media = ctx.media;
        final AppPrefs prefs = ctx.prefs;
        final long animStartMs = ctx.animStartMs;
        final int railBg = ctx.effRailBg(th);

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
                        int segCol = lerpColor(c1, c2, i / (float) (count - 1));
                        if (i == lit - 1) {
                            fillPaint.setColor(withAlpha(segCol, 0.34f));
                            c.drawRoundRect(
                                    tmpRect.left - dp(1.4f), tmpRect.top - dp(1.4f),
                                    tmpRect.right + dp(1.4f), tmpRect.bottom + dp(1.4f),
                                    dp(2.2f), dp(2.2f), fillPaint
                            );
                        }
                        fillPaint.setColor(withAlpha(segCol, 0.96f));
                    } else {
                        fillPaint.setColor(railBg);
                    }
                    c.drawRoundRect(tmpRect, dp(1.2f), dp(1.2f), fillPaint);
                }
                break;
            }
            case HAIRLINE_TICK: {
                float railH = dp(1.6f);
                c.drawRect(rProgress.left, rcy - railH * 0.5f, rProgress.right, rcy + railH * 0.5f, fillPaintWith(railBg));
                // Subtle micro-graduations along precision hairline
                strokePaint.setStrokeWidth(dp(0.65f));
                strokePaint.setColor(rgba(255, 255, 255, 0.20f));
                for (int i = 1; i < 8; i++) {
                    float gx = rProgress.left + rProgress.width() * (i / 8f);
                    c.drawLine(gx, rcy - dp(2.0f), gx, rcy + dp(2.0f), strokePaint);
                }
                if (ratio > 0.002f) {
                    float fx = rProgress.left + Math.max(dp(2f), rProgress.width() * ratio);
                    c.drawRect(rProgress.left, rcy - railH * 0.5f, fx, rcy + railH * 0.5f, fillPaintWith(withAlpha(c1, 0.98f)));
                    // Soft monochrome laser halo behind precision needle
                    c.drawRect(fx - dp(2.4f), rcy - dp(4.8f), fx + dp(2.4f), rcy + dp(4.8f), fillPaintWith(rgba(255, 255, 255, 0.24f)));
                    c.drawRect(fx - dp(0.9f), rcy - dp(4.2f), fx + dp(0.9f), rcy + dp(4.2f), fillPaintWith(Color.WHITE));
                }
                break;
            }
            case TICKED: {
                float railH = dp(3.4f);
                tmpRect.set(rProgress.left, rcy - railH * 0.5f, rProgress.right, rcy + railH * 0.5f);
                c.drawRoundRect(tmpRect, dp(1.5f), dp(1.5f), fillPaintWith(railBg));
                strokePaint.setStrokeWidth(dp(0.8f));
                strokePaint.setColor(rgba(255, 255, 255, 0.22f));
                for (int i = 1; i < 8; i++) {
                    float txm = rProgress.left + rProgress.width() * (i / 8f);
                    c.drawLine(txm, rcy - dp(3.5f), txm, rcy + dp(3.5f), strokePaint);
                }
                if (ratio > 0.002f) {
                    float fw = Math.max(railH, rProgress.width() * ratio);
                    tmpRect.set(rProgress.left, rcy - railH * 0.5f, rProgress.left + fw, rcy + railH * 0.5f);
                    int startCol = withAlpha(c2, 0.94f);
                    int endCol = withAlpha(c1, 0.98f);
                    if (cachedProgShader == null || cachedProgStyle != AppTheme.ProgressStyle.TICKED
                            || Math.abs(fw - cachedProgW) > 1.0f
                            || startCol != cachedProgStart || endCol != cachedProgEnd) {
                        cachedProgStyle = AppTheme.ProgressStyle.TICKED;
                        cachedProgW = fw;
                        cachedProgStart = startCol;
                        cachedProgEnd = endCol;
                        cachedProgShader = new LinearGradient(
                                tmpRect.left, 0f, tmpRect.right, 0f,
                                startCol, endCol, Shader.TileMode.CLAMP
                        );
                    }
                    fillPaint.setShader(cachedProgShader);
                    c.drawRoundRect(tmpRect, dp(1.5f), dp(1.5f), fillPaint);
                    fillPaint.setShader(null);
                }
                // Glowing arctic ice-diamond marker at progress tip
                float txIce = rProgress.left + rProgress.width() * ratio;
                float idh = dp(3.6f), idw = dp(2.4f);
                drawTri(c, txIce, rcy - idh, txIce - idw, rcy, txIce, rcy + idh, rgba(236, 239, 244, 0.98f));
                drawTri(c, txIce, rcy - idh, txIce, rcy + idh, txIce + idw, rcy, withAlpha(c1, 0.98f));
                break;
            }
            case HYPER_WAVE: {
                float railH = dp(2.8f);
                float fillX = rProgress.left + rProgress.width() * ratio;
                if (fillX < rProgress.right - dp(1f)) {
                    tmpRect.set(fillX, rcy - railH * 0.5f, rProgress.right, rcy + railH * 0.5f);
                    c.drawRoundRect(tmpRect, railH * 0.5f, railH * 0.5f, fillPaintWith(railBg));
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
                c.drawRoundRect(tmpRect, dp(1.4f), dp(1.4f), fillPaintWith(railBg));
                // 15 alternating brass calibration tick marks
                strokePaint.setStrokeWidth(dp(0.75f));
                strokePaint.setColor(withAlpha(c1, 0.42f));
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
                // Classic red-orange tuning needle (re-tinted when cover tint is ON)
                float nx = rProgress.left + rProgress.width() * ratio;
                tmpRect.set(nx - dp(1.0f), rcy - dp(5.2f), nx + dp(1.0f), rcy + dp(5.2f));
                c.drawRoundRect(tmpRect, dp(0.8f), dp(0.8f), fillPaintWith(ctx.retintColor(rgba(235, 70, 42, 0.98f), withAlpha(c2, 0.98f), 0.90f)));
                break;
            }
            case AERO_GLOSS: {
                float railH = dp(4.4f);
                tmpRect.set(rProgress.left, rcy - railH * 0.5f, rProgress.right, rcy + railH * 0.5f);
                c.drawRoundRect(tmpRect, railH * 0.5f, railH * 0.5f, fillPaintWith(railBg));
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
                    fillPaint.setColor(frac <= ratio ? withAlpha(c1, 0.96f) : railBg);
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
                float railH = dp(3.6f);
                tmpRect.set(rProgress.left, rcy - railH * 0.5f, rProgress.right, rcy + railH * 0.5f);
                c.drawRoundRect(tmpRect, railH * 0.5f, railH * 0.5f, fillPaintWith(railBg));
                if (ratio > 0.002f) {
                    float fw = Math.max(railH, rProgress.width() * ratio);
                    tmpRect.set(rProgress.left, rcy - railH * 0.5f, rProgress.left + fw, rcy + railH * 0.5f);
                    int startCol = withAlpha(c2, 0.96f);
                    int endCol = withAlpha(c1, 0.99f);
                    if (cachedProgShader == null || cachedProgStyle != AppTheme.ProgressStyle.SOLID_SPOTIFY
                            || Math.abs(fw - cachedProgW) > 1.0f
                            || startCol != cachedProgStart || endCol != cachedProgEnd) {
                        cachedProgStyle = AppTheme.ProgressStyle.SOLID_SPOTIFY;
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
                    tmpRect.set(rProgress.left + dp(1f), rcy - railH * 0.36f, rProgress.left + fw - dp(1f), rcy - dp(0.1f));
                    if (tmpRect.right > tmpRect.left) {
                        c.drawRoundRect(tmpRect, dp(0.8f), dp(0.8f), fillPaintWith(rgba(255, 255, 255, 0.24f)));
                    }
                    float tipX = rProgress.left + fw;
                    fillPaint.setColor(withAlpha(c1, 0.34f));
                    c.drawCircle(tipX, rcy, dp(3.4f), fillPaint);
                    fillPaint.setColor(Color.WHITE);
                    c.drawCircle(tipX, rcy, dp(2.1f), fillPaint);
                }
                break;
            }
            case YT_RED_BAR: {
                float railH = dp(2.6f);
                tmpRect.set(rProgress.left, rcy - railH * 0.5f, rProgress.right, rcy + railH * 0.5f);
                c.drawRoundRect(tmpRect, railH * 0.5f, railH * 0.5f, fillPaintWith(railBg));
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
                c.drawRoundRect(tmpRect, railH * 0.5f, railH * 0.5f, fillPaintWith(railBg));
                // Fine pocket-watch brass graduation ticks along ornate rail
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.65f));
                strokePaint.setColor(withAlpha(c2, 0.34f));
                for (int ti = 1; ti < 12; ti++) {
                    float gx = rProgress.left + rProgress.width() * (ti / 12f);
                    float thk = (ti % 3 == 0) ? dp(3.0f) : dp(1.8f);
                    c.drawLine(gx, rcy - thk, gx, rcy + thk, strokePaint);
                }
                if (ratio > 0.002f) {
                    float fw = Math.max(railH, rProgress.width() * ratio);
                    tmpRect.set(rProgress.left, rcy - railH * 0.5f, rProgress.left + fw, rcy + railH * 0.5f);
                    int startCol = withAlpha(c1, 0.95f);
                    int endCol = withAlpha(c2, 0.98f);
                    if (cachedProgShader == null || cachedProgStyle != AppTheme.ProgressStyle.ORNATE_RAIL
                            || Math.abs(fw - cachedProgW) > 1.0f
                            || startCol != cachedProgStart || endCol != cachedProgEnd) {
                        cachedProgStyle = AppTheme.ProgressStyle.ORNATE_RAIL;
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
                // ZZZ Combat Decibel Gauge (0–3000 dB)
                float railH = dp(6.2f);
                float rTop = rcy - railH * 0.5f;
                float rBot = rcy + railH * 0.5f;
                // Comic jet-black hard-shadow offset (+1.2, +1.2)
                tmpRect.set(rProgress.left + dp(1.2f), rTop + dp(1.2f), rProgress.right + dp(1.2f), rBot + dp(1.2f));
                c.drawRoundRect(tmpRect, dp(1.8f), dp(1.8f), fillPaintWith(rgba(0, 0, 0, 0.62f)));
                tmpRect.set(rProgress.left, rTop, rProgress.right, rBot);
                c.drawRoundRect(tmpRect, dp(1.8f), dp(1.8f), fillPaintWith(railBg));
                // 3-tier Decibel dividers (1000 / 2000 dB)
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.85f));
                strokePaint.setColor(rgba(255, 255, 255, 0.24f));
                for (int ti = 1; ti <= 2; ti++) {
                    float dx = rProgress.left + rProgress.width() * (ti / 3f);
                    c.drawLine(dx, rTop + dp(0.8f), dx, rBot - dp(0.8f), strokePaint);
                }
                // Small c2 MAX terminal cap block on right end
                tmpRect.set(rProgress.right - dp(3.1f), rTop + dp(0.9f), rProgress.right - dp(0.7f), rBot - dp(0.9f));
                c.drawRoundRect(tmpRect, dp(0.7f), dp(0.7f), fillPaintWith(withAlpha(c2, 0.85f)));
                if (ratio > 0.002f) {
                    float fw = Math.max(railH, rProgress.width() * ratio);
                    tmpRect.set(rProgress.left, rTop, rProgress.left + fw, rBot);
                    int startCol = withAlpha(c1, 0.99f);
                    int endCol = withAlpha(c2, 0.99f);
                    if (cachedProgShader == null || cachedProgStyle != AppTheme.ProgressStyle.ZZZ_HAZARD
                            || Math.abs(fw - cachedProgW) > 1.0f
                            || startCol != cachedProgStart || endCol != cachedProgEnd) {
                        cachedProgStyle = AppTheme.ProgressStyle.ZZZ_HAZARD;
                        cachedProgW = fw;
                        cachedProgStart = startCol;
                        cachedProgEnd = endCol;
                        cachedProgShader = new LinearGradient(
                                tmpRect.left, 0f, tmpRect.right, 0f,
                                startCol, endCol, Shader.TileMode.CLAMP
                        );
                    }
                    fillPaint.setShader(cachedProgShader);
                    c.drawRoundRect(tmpRect, dp(1.6f), dp(1.6f), fillPaint);
                    fillPaint.setShader(null);
                    // Animated scrolling slanted dark hazard stripes clamped inside fill rect (zero clipPath)
                    float period = dp(7.0f);
                    float shift = media.playing
                            ? (((SystemClock.elapsedRealtime() - animStartMs) * 0.001f * dp(12.5f)) % period)
                            : 0f;
                    float slant = dp(2.8f);
                    strokePaint.setShader(null);
                    strokePaint.setStrokeWidth(dp(1.6f));
                    strokePaint.setColor(rgba(16, 16, 20, 0.52f));
                    for (float nx = tmpRect.left + shift; nx < tmpRect.right + slant; nx += period) {
                        float uLo = Math.max(0f, (nx - tmpRect.right) / slant);
                        float uHi = Math.min(1f, (nx - tmpRect.left) / slant);
                        if (uHi > uLo + 0.02f) {
                            c.drawLine(
                                    nx - slant * uLo, rTop + railH * uLo,
                                    nx - slant * uHi, rTop + railH * uHi,
                                    strokePaint
                            );
                        }
                    }
                    // Crisp upper white gloss highlight strip
                    if (fw > dp(2.5f)) {
                        c.drawRect(tmpRect.left + dp(1.2f), rTop + dp(0.85f),
                                tmpRect.right - dp(1.2f), rTop + dp(1.85f),
                                fillPaintWith(rgba(255, 255, 255, 0.36f)));
                    }
                }
                // Pitch-black outer housing border
                tmpRect.set(rProgress.left, rTop, rProgress.right, rBot);
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(1.1f));
                strokePaint.setColor(rgba(0, 0, 0, 0.92f));
                c.drawRoundRect(tmpRect, dp(1.8f), dp(1.8f), strokePaint);
                // Slanted kinetic ZZZ parallelogram playhead with comic outline & white slash
                float txDot = rProgress.left + rProgress.width() * ratio;
                float slant = dp(2.0f);
                float pw = dp(2.2f);
                float hy = dp(5.4f);
                // Glow halo
                fillPaint.setColor(withAlpha(c2, 0.28f));
                c.drawRoundRect(txDot - pw - dp(2.4f), rcy - hy - dp(1.2f),
                        txDot + pw + dp(2.4f), rcy + hy + dp(1.2f), dp(2.0f), dp(2.0f), fillPaint);
                // Black comic outline quad
                float ow = pw + dp(0.95f), oh = hy + dp(0.95f), os = slant + dp(0.35f);
                iconPath.reset();
                iconPath.moveTo(txDot - ow + os, rcy - oh);
                iconPath.lineTo(txDot + ow + os, rcy - oh);
                iconPath.lineTo(txDot + ow - os, rcy + oh);
                iconPath.lineTo(txDot - ow - os, rcy + oh);
                iconPath.close();
                fillPaint.setColor(rgba(0, 0, 0, 0.96f));
                c.drawPath(iconPath, fillPaint);
                // Vivid c2 core quad
                iconPath.reset();
                iconPath.moveTo(txDot - pw + slant, rcy - hy);
                iconPath.lineTo(txDot + pw + slant, rcy - hy);
                iconPath.lineTo(txDot + pw - slant, rcy + hy);
                iconPath.lineTo(txDot - pw - slant, rcy + hy);
                iconPath.close();
                fillPaint.setColor(withAlpha(c2, 0.99f));
                c.drawPath(iconPath, fillPaint);
                // Tilted pure-white center slash line
                strokePaint.setStrokeWidth(dp(0.9f));
                strokePaint.setColor(rgba(255, 255, 255, 0.94f));
                c.drawLine(txDot + slant * 0.8f, rcy - hy + dp(1.1f), txDot - slant * 0.8f, rcy + hy - dp(1.1f), strokePaint);
                break;
            }
            case WARP_TRAIL: {
                warpRenderer.drawWarpTrail(c, th, c1, c2, ratio, rcy);
                break;
            }
            case DISCORD_BAR: {
                float railH = dp(3.2f);
                tmpRect.set(rProgress.left, rcy - railH * 0.5f, rProgress.right, rcy + railH * 0.5f);
                c.drawRoundRect(tmpRect, railH * 0.5f, railH * 0.5f, fillPaintWith(railBg));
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
                fillPaint.setColor(railBg);
                c.drawRect(tmpRect, fillPaint);
                if (ratio > 0.002f) {
                    float fw = Math.max(dp(1.5f), rProgress.width() * ratio);
                    fillPaint.setColor(withAlpha(c1, 0.98f));
                    c.drawRect(tmpRect.left, tmpRect.top, tmpRect.left + fw, tmpRect.bottom, fillPaint);
                    fillPaint.setColor(ctx.retintColor(rgba(153, 240, 128, 0.62f), withAlpha(lerpColor(c1, Color.WHITE, 0.35f), 0.62f), 0.90f));
                    c.drawRect(tmpRect.left, tmpRect.top, tmpRect.left + fw, tmpRect.top + dp(1.4f), fillPaint);
                    fillPaint.setColor(ctx.retintColor(rgba(46, 133, 56, 0.78f), withAlpha(lerpColor(c1, Color.BLACK, 0.35f), 0.78f), 0.90f));
                    c.drawRect(tmpRect.left, tmpRect.bottom - dp(1.2f), tmpRect.left + fw, tmpRect.bottom, fillPaint);
                }
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.8f));
                strokePaint.setColor(rgba(10, 13, 15, 0.76f));
                for (int i = 1; i < 16; i++) {
                    float tkx = tmpRect.left + rProgress.width() * (i / 16f);
                    c.drawLine(tkx, tmpRect.top, tkx, tmpRect.bottom, strokePaint);
                }
                strokePaint.setColor(rgba(10, 13, 15, 0.88f));
                c.drawRect(tmpRect, strokePaint);
                // Pixel XP Orb square at progress tip
                float txOrb = rProgress.left + rProgress.width() * ratio;
                float hs = dp(2.0f);
                fillPaint.setColor(withAlpha(c1, 1f));
                c.drawRect(txOrb - hs, rcy - hs, txOrb + hs, rcy + hs, fillPaint);
                fillPaint.setColor(rgba(235, 255, 224, 0.96f));
                c.drawRect(txOrb - dp(1.1f), rcy - dp(1.1f), txOrb + dp(0.3f), rcy + dp(0.3f), fillPaint);
                strokePaint.setColor(rgba(10, 13, 15, 0.92f));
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
                    c.drawRoundRect(tmpRect, dp(1.2f), dp(1.2f), fillPaintWith(railBg));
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
                c.drawRoundRect(tmpRect, railH * 0.5f, railH * 0.5f, fillPaintWith(railBg));
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.75f));
                strokePaint.setColor(withAlpha(c2, 0.28f));
                c.drawRoundRect(tmpRect, railH * 0.5f, railH * 0.5f, strokePaint);
                if (ratio > 0.002f) {
                    float fw = Math.max(railH, rProgress.width() * ratio);
                    tmpRect.set(rProgress.left, rcy - railH * 0.5f, rProgress.left + fw, rcy + railH * 0.5f);
                    int startCol = ctx.retintColor(rgba(115, 242, 87, 0.98f), withAlpha(c2, 0.98f), 0.90f);
                    int endCol = withAlpha(c1, 0.99f);
                    if (cachedProgShader == null || cachedProgStyle != AppTheme.ProgressStyle.MOOD_BAR
                            || Math.abs(fw - cachedProgW) > 1.0f
                            || startCol != cachedProgStart || endCol != cachedProgEnd) {
                        cachedProgStyle = AppTheme.ProgressStyle.MOOD_BAR;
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
                int gHi = ctx.retintColor(rgba(92, 242, 97, 1f), withAlpha(c1, 1f), 0.90f);
                int gLo = ctx.retintColor(rgba(20, 158, 51, 1f), withAlpha(c2, 1f), 0.90f);
                drawTri(c, txDot, rcy - dh, txDot - dw, rcy, txDot, rcy + dh, gHi);
                drawTri(c, txDot, rcy - dh, txDot, rcy + dh, txDot + dw, rcy, gLo);
                strokePaint.setColor(rgba(255, 255, 255, 0.85f));
                c.drawLine(txDot, rcy - dh, txDot - dw, rcy, strokePaint);
                break;
            }
            case MANA_BAR: {
                // MLBB 5-Tier Mythic / Kill-Streak Progress Bar
                float railH = dp(4.4f);
                float hy = rcy - dp(0.6f);
                tmpRect.set(rProgress.left, hy - railH * 0.5f, rProgress.right, hy + railH * 0.5f);
                c.drawRoundRect(tmpRect, dp(1.8f), dp(1.8f), fillPaintWith(railBg));
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.75f));
                strokePaint.setColor(withAlpha(c1, 0.54f));
                c.drawRoundRect(tmpRect, dp(1.8f), dp(1.8f), strokePaint);
                if (ratio > 0.002f) {
                    float fw = Math.max(dp(3.5f), rProgress.width() * ratio);
                    tmpRect.set(rProgress.left, hy - railH * 0.5f, rProgress.left + fw, hy + railH * 0.5f);
                    int startCol = ctx.retintColor(rgba(139, 61, 255, 0.98f), withAlpha(lerpColor(c2, c1, 0.35f), 0.98f), 0.88f);
                    int endCol = withAlpha(c1, 0.99f);
                    if (cachedProgShader == null || cachedProgStyle != AppTheme.ProgressStyle.MANA_BAR
                            || Math.abs(fw - cachedProgW) > 1.0f
                            || startCol != cachedProgStart || endCol != cachedProgEnd) {
                        cachedProgStyle = AppTheme.ProgressStyle.MANA_BAR;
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
            case VOCALOID_PITCH: {
                // Hatsune Miku Vocaloid DAW / Piano-Roll Pitch-Bend Ribbon
                float railH = dp(5.4f);
                float rx = rProgress.left;
                float rw = rProgress.width();
                float fillX = rx + rw * ratio;
                float tSec = media.playing ? ((SystemClock.elapsedRealtime() - animStartMs) * 0.001f) : 0f;

                // Recessed DAW track housing + measure ticks
                tmpRect.set(rx, rcy - railH * 0.5f, rProgress.right, rcy + railH * 0.5f);
                fillPaint.setShader(null);
                fillPaint.setColor(railBg);
                c.drawRoundRect(tmpRect, dp(2.2f), dp(2.2f), fillPaint);
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.7f));
                strokePaint.setColor(withAlpha(c1, 0.28f));
                c.drawRoundRect(tmpRect, dp(2.2f), dp(2.2f), strokePaint);

                // Subtle measure divider ticks
                strokePaint.setColor(withAlpha(c1, 0.22f));
                for (int mi = 1; mi < 8; mi++) {
                    float mx = rx + rw * (mi / 8f);
                    c.drawLine(mx, rcy - railH * 0.44f, mx, rcy + railH * 0.44f, strokePaint);
                }

                // Dual-lane luminous MIDI note blocks inside the piano-roll track
                float step = dp(11f);
                int idx = 0;
                for (float nx = rx + dp(2f); nx < rProgress.right - dp(4f); nx += step, idx++) {
                    float nw = Math.min(dp(6.5f + (idx % 3) * 1.4f), rProgress.right - dp(2f) - nx);
                    if (nw <= dp(2f)) break;
                    boolean upperLane = ((idx * 5 + 1) % 3) != 0;
                    float ny = upperLane ? (rcy - dp(1.55f)) : (rcy + dp(0.35f));
                    boolean played = (nx + nw * 0.4f) <= fillX;
                    int col = played
                            ? withAlpha(lerpColor(c1, c2, (nx - rx) / Math.max(1f, rw)), 0.92f)
                            : withAlpha(c1, 0.20f);
                    fillPaint.setColor(col);
                    tmpRect.set(nx, ny, nx + nw, ny + dp(1.35f));
                    c.drawRoundRect(tmpRect, dp(0.65f), dp(0.65f), fillPaint);
                }

                // Laser teal -> magenta pitch-bend fill ribbon
                if (ratio > 0.002f) {
                    float fw = Math.max(dp(3f), rw * ratio);
                    int startCol = withAlpha(c1, 0.96f);
                    int endCol = withAlpha(c2, 0.99f);
                    if (cachedProgShader == null || cachedProgStyle != AppTheme.ProgressStyle.VOCALOID_PITCH
                            || Math.abs(fw - cachedProgW) > 1.0f
                            || startCol != cachedProgStart || endCol != cachedProgEnd) {
                        cachedProgStyle = AppTheme.ProgressStyle.VOCALOID_PITCH;
                        cachedProgW = fw;
                        cachedProgStart = startCol;
                        cachedProgEnd = endCol;
                        cachedProgShader = new LinearGradient(rx, 0f, rx + fw, 0f, startCol, endCol, Shader.TileMode.CLAMP);
                    }
                    // Smooth animated synth pitch-bend wave tracing the filled ribbon
                    strokePaint.setShader(cachedProgShader);
                    strokePaint.setStrokeWidth(dp(1.85f));
                    wavePath.reset();
                    float wStep = dp(3.0f);
                    float amp = media.playing ? dp(1.65f) : dp(0.55f);
                    float x = rx;
                    wavePath.moveTo(x, rcy + amp * (float) Math.sin(-tSec * 5.2f));
                    while (x < fillX) {
                        x = Math.min(fillX, x + wStep);
                        float ny = rcy + amp * (float) Math.sin((x - rx) / dp(7.5f) - tSec * 5.2f);
                        wavePath.lineTo(x, ny);
                    }
                    c.drawPath(wavePath, strokePaint);
                    strokePaint.setShader(null);
                }

                // Double-diamond magenta-teal starburst playhead
                fillPaint.setShader(null);
                fillPaint.setColor(withAlpha(c2, 0.28f));
                c.drawCircle(fillX, rcy, dp(5.2f), fillPaint);
                float sr = dp(4.2f);
                float tw = sr * 0.30f;
                iconPath.reset();
                iconPath.moveTo(fillX, rcy - sr);
                iconPath.lineTo(fillX + tw, rcy - tw);
                iconPath.lineTo(fillX + sr, rcy);
                iconPath.lineTo(fillX + tw, rcy + tw);
                iconPath.lineTo(fillX, rcy + sr);
                iconPath.lineTo(fillX - tw, rcy + tw);
                iconPath.lineTo(fillX - sr, rcy);
                iconPath.lineTo(fillX - tw, rcy - tw);
                iconPath.close();
                fillPaint.setColor(withAlpha(c2, 0.99f));
                c.drawPath(iconPath, fillPaint);
                fillPaint.setColor(Color.WHITE);
                c.drawCircle(fillX, rcy, dp(1.45f), fillPaint);
                break;
            }
            case UTAU_WAVE: {
                // Kasane Teto: Brass-framed crimson ribbon with corkscrew spiral threads + conical drill-bit playhead
                float railH = dp(4.8f);
                tmpRect.set(rProgress.left, rcy - railH * 0.5f, rProgress.right, rcy + railH * 0.5f);
                c.drawRoundRect(tmpRect, railH * 0.5f, railH * 0.5f, fillPaintWith(railBg));
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.85f));
                strokePaint.setColor(withAlpha(c2, 0.56f));
                c.drawRoundRect(tmpRect, railH * 0.5f, railH * 0.5f, strokePaint);
                if (ratio > 0.002f) {
                    float fw = Math.max(railH, rProgress.width() * ratio);
                    tmpRect.set(rProgress.left, rcy - railH * 0.5f, rProgress.left + fw, rcy + railH * 0.5f);
                    fillPaint.setShader(getPillGradient(rProgress.left, fw, withAlpha(c1, 0.98f), withAlpha(c2, 0.99f)));
                    c.drawRoundRect(tmpRect, railH * 0.5f, railH * 0.5f, fillPaint);
                    fillPaint.setShader(null);
                    float step = dp(7.6f);
                    float scroll = media.playing ? (float) (((SystemClock.elapsedRealtime() - animStartMs) * 0.022) % step) : 0f;
                    strokePaint.setStrokeWidth(dp(0.9f));
                    strokePaint.setColor(rgba(255, 235, 199, 0.40f));
                    for (float sx = rProgress.left + dp(1.8f) + scroll; sx + dp(2.4f) < rProgress.left + fw - dp(1.5f); sx += step) {
                        c.drawLine(sx, tmpRect.bottom - dp(0.8f), sx + dp(2.6f), tmpRect.top + dp(0.8f), strokePaint);
                    }
                }
                // Conical drill-bit playhead with gold spiral threads
                float tx = rProgress.left + rProgress.width() * ratio;
                float dr = dp(4.2f);
                fillPaint.setColor(withAlpha(c2, 0.28f));
                c.drawCircle(tx, rcy, dr + dp(2.0f), fillPaint);
                float tipX = tx + dr * 1.45f;
                float baseX = tx - dr * 0.85f;
                drawTri(c, baseX, rcy - dr * 0.85f, tipX, rcy, baseX, rcy + dr * 0.85f, withAlpha(c1, 0.99f));
                strokePaint.setStrokeWidth(dp(1.0f));
                strokePaint.setColor(withAlpha(c2, 0.98f));
                c.drawLine(baseX + dp(0.4f), rcy - dr * 0.68f, baseX + dp(0.4f), rcy + dr * 0.68f, strokePaint);
                c.drawLine(tx - dr * 0.22f, rcy - dr * 0.52f, tx + dr * 0.14f, rcy + dr * 0.46f, strokePaint);
                c.drawLine(tx + dr * 0.38f, rcy - dr * 0.30f, tx + dr * 0.68f, rcy + dr * 0.26f, strokePaint);
                fillPaint.setColor(rgba(255, 245, 224, 0.98f));
                c.drawCircle(tipX - dp(0.7f), rcy, dp(0.95f), fillPaint);
                break;
            }
            case NERU_BEEP: {
                // Akita Neru: Discrete 18-cell retro Keitai LCD progress meter + glowing amber cursor
                float railH = dp(5.8f);
                tmpRect.set(rProgress.left, rcy - railH * 0.5f, rProgress.right, rcy + railH * 0.5f);
                c.drawRoundRect(tmpRect, dp(1.8f), dp(1.8f), fillPaintWith(rgba(10, 13, 10, 0.90f)));
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.85f));
                strokePaint.setColor(withAlpha(c1, 0.62f));
                c.drawRoundRect(tmpRect, dp(1.8f), dp(1.8f), strokePaint);
                int cells = 18;
                float pad = dp(1.6f);
                float gap = dp(1.5f);
                float innerW = Math.max(dp(16f), rProgress.width() - pad * 2f);
                float cellW = Math.max(dp(1.6f), (innerW - gap * (cells - 1)) / cells);
                float cellTop = rcy - railH * 0.5f + pad;
                float cellBot = rcy + railH * 0.5f - pad;
                float exactPos = ratio * cells;
                int activeIdx = Math.min(cells - 1, (int) Math.floor(exactPos));
                for (int i = 0; i < cells; i++) {
                    float cxCell = rProgress.left + pad + i * (cellW + gap);
                    if (i + 1f <= exactPos) {
                        fillPaint.setColor(withAlpha(c1, 0.96f));
                    } else if (i == activeIdx && ratio > 0.002f) {
                        fillPaint.setColor(withAlpha(c2, 0.98f));
                    } else {
                        fillPaint.setColor(withAlpha(c1, 0.14f));
                    }
                    c.drawRect(cxCell, cellTop, cxCell + cellW, cellBot, fillPaint);
                }
                float tx = Math.max(rProgress.left + dp(1.6f), Math.min(rProgress.right - dp(1.6f), rProgress.left + rProgress.width() * ratio));
                float ch = railH * 0.5f + dp(1.9f);
                fillPaint.setColor(withAlpha(c2, 0.98f));
                c.drawRect(tx - dp(1.3f), rcy - ch, tx + dp(1.3f), rcy + ch, fillPaint);
                fillPaint.setColor(rgba(255, 252, 230, 0.98f));
                c.drawRect(tx - dp(0.55f), rcy - ch + dp(1.0f), tx + dp(0.55f), rcy + ch - dp(1.0f), fillPaint);
                break;
            }
            case JUDGMENT_CUT: {
                // DMC 5 Vergil: Unsheathed Yamato blade w/ gold tsuba/habaki, hamon wave, kojiri & 4-pt slash star playhead
                float railH = dp(4.8f);
                int gold = rgba(240, 207, 112, 0.96f);
                tmpRect.set(rProgress.left, rcy - railH * 0.5f, rProgress.right, rcy + railH * 0.5f);
                c.drawRoundRect(tmpRect, dp(1.8f), dp(1.8f), fillPaintWith(railBg));
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.7f));
                strokePaint.setColor(rgba(214, 240, 255, 0.28f));
                for (int gi = 1; gi <= 3; gi++) {
                    float gx = rProgress.left + rProgress.width() * (gi * 0.25f);
                    c.drawLine(gx, tmpRect.top + dp(0.6f), gx, tmpRect.bottom - dp(0.6f), strokePaint);
                }
                // Gold Kojiri end-cap on right tip
                fillPaint.setColor(rgba(238, 204, 112, 0.58f));
                c.drawRoundRect(rProgress.right - dp(3.2f), tmpRect.top + dp(0.25f), rProgress.right, tmpRect.bottom - dp(0.25f), dp(0.8f), dp(0.8f), fillPaint);
                strokePaint.setStrokeWidth(dp(0.85f));
                strokePaint.setColor(withAlpha(c1, 0.62f));
                c.drawRoundRect(tmpRect, dp(1.8f), dp(1.8f), strokePaint);

                if (ratio > 0.002f) {
                    float fw = Math.max(railH, rProgress.width() * ratio);
                    tmpRect.set(rProgress.left, rcy - railH * 0.5f, rProgress.left + fw, rcy + railH * 0.5f);
                    fillPaint.setShader(getPillGradient(rProgress.left, fw, withAlpha(c1, 0.98f), withAlpha(c2, 0.99f)));
                    c.drawRoundRect(tmpRect, dp(1.8f), dp(1.8f), fillPaint);
                    fillPaint.setShader(null);
                    // Mirror-white shinogi spine + hamon temper wave
                    strokePaint.setStrokeWidth(dp(0.95f));
                    strokePaint.setColor(rgba(250, 252, 255, 0.94f));
                    c.drawLine(tmpRect.left + dp(3.2f), tmpRect.top + dp(0.95f), tmpRect.right - dp(1.2f), tmpRect.top + dp(0.95f), strokePaint);
                    if (fw > dp(16f)) {
                        strokePaint.setStrokeWidth(dp(0.65f));
                        strokePaint.setColor(rgba(245, 252, 255, 0.44f));
                        for (float hx = tmpRect.left + dp(9f); hx < tmpRect.right - dp(5f); hx += dp(9.5f)) {
                            c.drawLine(hx, rcy + dp(0.5f), hx + dp(3.2f), rcy - dp(0.5f), strokePaint);
                        }
                    }
                    if (media.playing && fw > dp(14f)) {
                        float gx = tmpRect.left + (float) (((SystemClock.elapsedRealtime() - animStartMs) * 0.062) % fw);
                        strokePaint.setStrokeWidth(dp(1.1f));
                        strokePaint.setColor(rgba(247, 252, 255, 0.80f));
                        c.drawLine(Math.max(tmpRect.left, gx - dp(4.2f)), tmpRect.bottom - dp(0.6f), Math.min(tmpRect.right, gx + dp(4.2f)), tmpRect.top + dp(0.6f), strokePaint);
                    }
                }
                // Antique-gold Yamato Tsuba crossguard + Habaki collar at left origin
                fillPaint.setColor(gold);
                c.drawRoundRect(rProgress.left - dp(1.2f), rcy - railH * 0.88f, rProgress.left + dp(0.8f), rcy + railH * 0.88f, dp(0.8f), dp(0.8f), fillPaint);
                fillPaint.setColor(rgba(238, 204, 112, 0.88f));
                c.drawRoundRect(rProgress.left + dp(0.9f), rcy - railH * 0.54f, rProgress.left + dp(3.4f), rcy + railH * 0.54f, dp(0.7f), dp(0.7f), fillPaint);

                // Dimensional Judgment Cut Slash + 4-pt Katana Star Playhead
                float tx = rProgress.left + rProgress.width() * ratio;
                float sr = dp(5.2f);
                fillPaint.setColor(withAlpha(c1, 0.30f));
                c.drawCircle(tx, rcy, sr + dp(1.8f), fillPaint);
                strokePaint.setStrokeCap(Paint.Cap.ROUND);
                strokePaint.setStrokeWidth(dp(2.1f));
                strokePaint.setColor(withAlpha(c1, 0.99f));
                c.drawLine(tx - sr * 0.74f, rcy + sr * 0.88f, tx + sr * 0.74f, rcy - sr * 0.88f, strokePaint);
                strokePaint.setStrokeWidth(dp(1.2f));
                strokePaint.setColor(withAlpha(c2, 0.95f));
                c.drawLine(tx - sr * 0.56f, rcy - sr * 0.48f, tx + sr * 0.56f, rcy + sr * 0.48f, strokePaint);
                strokePaint.setStrokeWidth(dp(0.9f));
                strokePaint.setColor(rgba(250, 252, 255, 0.99f));
                c.drawLine(tx - sr * 0.62f, rcy + sr * 0.74f, tx + sr * 0.62f, rcy - sr * 0.74f, strokePaint);
                float st = sr * 0.50f;
                c.drawLine(tx - st, rcy, tx + st, rcy, strokePaint);
                c.drawLine(tx, rcy - st, tx, rcy + st, strokePaint);
                fillPaint.setColor(Color.WHITE);
                c.drawCircle(tx, rcy, dp(1.45f), fillPaint);
                break;
            }
            case STYLE_GAUGE: {
                // DMC 5 Dante: Gunmetal DSD split-blade flame gauge + crossguard + winged fiery diamond playhead
                float railH = dp(5.0f);
                tmpRect.set(rProgress.left, rcy - railH * 0.5f, rProgress.right, rcy + railH * 0.5f);
                c.drawRoundRect(tmpRect, dp(2.0f), dp(2.0f), fillPaintWith(railBg));
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.85f));
                strokePaint.setColor(rgba(194, 199, 212, 0.48f));
                c.drawRoundRect(tmpRect, dp(2.0f), dp(2.0f), strokePaint);
                if (ratio > 0.002f) {
                    float fw = Math.max(railH, rProgress.width() * ratio);
                    tmpRect.set(rProgress.left, rcy - railH * 0.5f, rProgress.left + fw, rcy + railH * 0.5f);
                    fillPaint.setShader(getPillGradient(rProgress.left, fw, withAlpha(c1, 0.98f), withAlpha(c2, 0.99f)));
                    c.drawRoundRect(tmpRect, dp(2.0f), dp(2.0f), fillPaint);
                    fillPaint.setShader(null);
                    // Bright white-gold split-blade center spine + drifting magma pulses
                    strokePaint.setStrokeWidth(dp(0.85f));
                    strokePaint.setColor(rgba(255, 242, 199, 0.56f));
                    c.drawLine(tmpRect.left + dp(1.8f), rcy, tmpRect.right - dp(1.6f), rcy, strokePaint);
                    float step = dp(11f);
                    float scroll = media.playing ? (float) (((SystemClock.elapsedRealtime() - animStartMs) * 0.026) % step) : 0f;
                    fillPaint.setColor(rgba(255, 245, 204, 0.56f));
                    for (float ex = tmpRect.left + dp(1.8f) + scroll; ex + dp(3.2f) < tmpRect.right - dp(1.6f); ex += step) {
                        c.drawRoundRect(ex, rcy - dp(0.7f), ex + dp(3.2f), rcy + dp(0.7f), dp(0.7f), dp(0.7f), fillPaint);
                    }
                }
                // Left DSD gunmetal crossguard hilt
                fillPaint.setColor(rgba(196, 202, 214, 0.92f));
                c.drawRoundRect(rProgress.left - dp(1.1f), rcy - railH * 0.85f, rProgress.left + dp(0.9f), rcy + railH * 0.85f, dp(0.8f), dp(0.8f), fillPaint);
                // Winged fiery diamond playhead
                float tx = rProgress.left + rProgress.width() * ratio;
                float dr = dp(4.5f);
                fillPaint.setColor(withAlpha(c2, 0.30f));
                c.drawCircle(tx, rcy, dr + dp(2.0f), fillPaint);
                // Swept wing spurs
                drawTri(c, tx - dr * 1.15f, rcy, tx - dr * 0.25f, rcy - dr * 0.65f, tx - dr * 0.25f, rcy + dr * 0.65f, withAlpha(c1, 0.95f));
                drawTri(c, tx + dr * 1.15f, rcy, tx + dr * 0.25f, rcy - dr * 0.65f, tx + dr * 0.25f, rcy + dr * 0.65f, withAlpha(c2, 0.95f));
                // Diamond magma core
                drawTri(c, tx, rcy - dr, tx + dr * 0.72f, rcy, tx, rcy + dr, withAlpha(c2, 0.99f));
                drawTri(c, tx, rcy - dr, tx, rcy + dr, tx - dr * 0.72f, rcy, withAlpha(c1, 0.99f));
                fillPaint.setColor(rgba(255, 248, 224, 0.98f));
                c.drawCircle(tx, rcy, dp(1.5f), fillPaint);
                break;
            }
            default: { // SMOOTH_GRADIENT / THICK_PILL
                boolean isThick = (th.progress == AppTheme.ProgressStyle.THICK_PILL);
                float railH = isThick ? dp(5.2f) : dp(3.6f);
                tmpRect.set(rProgress.left, rcy - railH * 0.5f, rProgress.right, rcy + railH * 0.5f);
                c.drawRoundRect(tmpRect, railH * 0.5f, railH * 0.5f, fillPaintWith(railBg));
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.6f));
                strokePaint.setColor(th.isLight ? rgba(20, 28, 42, 0.14f) : rgba(255, 255, 255, 0.14f));
                c.drawRoundRect(tmpRect, railH * 0.5f, railH * 0.5f, strokePaint);
                if (ratio > 0.002f) {
                    float fw = Math.max(railH, rProgress.width() * ratio);
                    tmpRect.set(rProgress.left, rcy - railH * 0.5f, rProgress.left + fw, rcy + railH * 0.5f);
                    int startCol = isThick
                            ? withAlpha(c2, 0.95f)
                            : ((th.bg == AppTheme.BgStyle.HORIZON || th.isLight) ? withAlpha(c2, 0.94f) : rgba(255, 255, 255, 0.92f));
                    int endCol = withAlpha(c1, 0.98f);
                    if (cachedProgShader == null || cachedProgStyle != th.progress
                            || Math.abs(fw - cachedProgW) > 1.0f
                            || startCol != cachedProgStart || endCol != cachedProgEnd) {
                        cachedProgStyle = th.progress;
                        cachedProgW = fw;
                        cachedProgStart = startCol;
                        cachedProgEnd = endCol;
                        if (isThick) {
                            int midCol = ctx.retintColor(rgba(245, 194, 231, 0.96f), withAlpha(lerpColor(c2, c1, 0.5f), 0.96f), 0.85f);
                            cachedProgShader = new LinearGradient(
                                    tmpRect.left, 0f, tmpRect.right, 0f,
                                    new int[]{startCol, midCol, endCol},
                                    new float[]{0f, 0.52f, 1f}, Shader.TileMode.CLAMP
                            );
                        } else {
                            cachedProgShader = new LinearGradient(
                                    tmpRect.left, 0f, tmpRect.right, 0f,
                                    startCol, endCol, Shader.TileMode.CLAMP
                            );
                        }
                    }
                    fillPaint.setShader(cachedProgShader);
                    c.drawRoundRect(tmpRect, railH * 0.5f, railH * 0.5f, fillPaint);
                    fillPaint.setShader(null);
                    // Upper glass gloss strip
                    tmpRect.set(rProgress.left + dp(1.2f), rcy - railH * 0.36f, rProgress.left + fw - dp(1.2f), rcy - dp(0.15f));
                    if (tmpRect.right > tmpRect.left) {
                        c.drawRoundRect(tmpRect, dp(0.8f), dp(0.8f), fillPaintWith(rgba(255, 255, 255, isThick ? 0.34f : 0.28f)));
                    }
                    // Tip micro-bead / pastel glowing orb
                    float tipX = rProgress.left + fw;
                    if (isThick) {
                        fillPaint.setColor(withAlpha(c1, 0.34f));
                        c.drawCircle(tipX, rcy, dp(4.2f), fillPaint);
                        fillPaint.setColor(Color.WHITE);
                        c.drawCircle(tipX, rcy, dp(2.7f), fillPaint);
                    } else {
                        fillPaint.setColor(withAlpha(c1, 0.30f));
                        c.drawCircle(tipX, rcy, dp(3.3f), fillPaint);
                        fillPaint.setColor(th.isLight ? withAlpha(c1, 0.98f) : Color.WHITE);
                        c.drawCircle(tipX, rcy, dp(2.0f), fillPaint);
                    }
                }
                break;
            }
        }
    }

    /**
     * Compact themed bottom hairline progress bar rendered across all 4 Pill sizes
     * (Nano, Mini, Normal, Large), tailored to all 20 ProgressStyle designs.
     */
    void drawPillMiniProgress(Canvas c, float left, float right, float cy, AppTheme th, int c1, int c2, float ratio) {
        float w = right - left;
        if (w < dp(12f)) return;
        final Paint fillPaint = ctx.fillPaint;
        final Paint strokePaint = ctx.strokePaint;
        final RectF tmpRect = ctx.tmpRect;
        final Path wavePath = ctx.wavePath;
        final int railBg = ctx.effRailBg(th);
        float fillX = left + w * clamp01(ratio);

        fillPaint.setShader(null);
        strokePaint.setShader(null);

        switch (th.progress) {
            case LED_SEGMENTS:
            case XP_BAR: {
                int count = (th.progress == AppTheme.ProgressStyle.XP_BAR) ? 10 : 12;
                float gap = dp(1.2f);
                float segW = Math.max(dp(1.2f), (w - gap * (count - 1)) / count);
                float h = dp(1.7f);
                int lit = Math.round(ratio * count);
                for (int i = 0; i < count; i++) {
                    float sx = left + i * (segW + gap);
                    fillPaint.setColor(i < lit
                            ? withAlpha(lerpColor(c1, c2, i / (float) Math.max(1, count - 1)), 0.95f)
                            : withAlpha(railBg, 0.45f));
                    c.drawRect(sx, cy - h * 0.5f, sx + segW, cy + h * 0.5f, fillPaint);
                }
                break;
            }
            case ARMOR_PLATES: {
                float gap = dp(2.0f);
                float segW = (w - gap * 2f) / 3f;
                float h = dp(1.8f);
                for (int i = 0; i < 3; i++) {
                    float sx = left + i * (segW + gap);
                    tmpRect.set(sx, cy - h * 0.5f, sx + segW, cy + h * 0.5f);
                    c.drawRoundRect(tmpRect, dp(0.6f), dp(0.6f), fillPaintWith(withAlpha(railBg, 0.50f)));
                    float frac = clamp01(ratio * 3f - i);
                    if (frac > 0.01f) {
                        tmpRect.set(sx, cy - h * 0.5f, sx + segW * frac, cy + h * 0.5f);
                        c.drawRoundRect(tmpRect, dp(0.6f), dp(0.6f), fillPaintWith(withAlpha(c1, 0.95f)));
                    }
                }
                break;
            }
            case ZZZ_HAZARD: {
                // Mini ZZZ Combat Decibel Gauge for Pill (zero shader allocs per frame)
                float h = dp(2.3f);
                float rTop = cy - h * 0.5f;
                float rBot = cy + h * 0.5f;
                tmpRect.set(left, rTop, right, rBot);
                c.drawRoundRect(tmpRect, dp(0.8f), dp(0.8f), fillPaintWith(withAlpha(railBg, 0.65f)));
                // Subtle 33%/66% tier ticks
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.6f));
                strokePaint.setColor(rgba(255, 255, 255, 0.28f));
                for (int ti = 1; ti <= 2; ti++) {
                    float dx = left + w * (ti / 3f);
                    c.drawLine(dx, rTop + dp(0.25f), dx, rBot - dp(0.25f), strokePaint);
                }
                if (ratio > 0.005f) {
                    float fw = Math.max(dp(2.2f), w * ratio);
                    tmpRect.set(left, rTop, left + fw, rBot);
                    fillPaint.setShader(getPillGradient(left, fw, withAlpha(c1, 0.99f), withAlpha(c2, 0.99f)));
                    c.drawRoundRect(tmpRect, dp(0.8f), dp(0.8f), fillPaint);
                    fillPaint.setShader(null);
                    float slant = dp(1.6f);
                    strokePaint.setStrokeWidth(dp(0.95f));
                    strokePaint.setColor(rgba(15, 15, 18, 0.56f));
                    for (float nx = left + dp(2.5f); nx < tmpRect.right + slant; nx += dp(5.2f)) {
                        float uLo = Math.max(0f, (nx - tmpRect.right) / slant);
                        float uHi = Math.min(1f, (nx - left) / slant);
                        if (uHi > uLo + 0.05f) {
                            c.drawLine(nx - slant * uLo, rTop + h * uLo, nx - slant * uHi, rTop + h * uHi, strokePaint);
                        }
                    }
                }
                tmpRect.set(left, rTop, right, rBot);
                strokePaint.setStrokeWidth(dp(0.7f));
                strokePaint.setColor(rgba(0, 0, 0, 0.88f));
                c.drawRoundRect(tmpRect, dp(0.8f), dp(0.8f), strokePaint);
                // Slanted kinetic c2 + white core spark tip
                float sl = dp(1.0f), pw = dp(1.2f), hy = dp(2.2f);
                final Path iconPath = ctx.iconPath;
                iconPath.reset();
                iconPath.moveTo(fillX - pw + sl, cy - hy);
                iconPath.lineTo(fillX + pw + sl, cy - hy);
                iconPath.lineTo(fillX + pw - sl, cy + hy);
                iconPath.lineTo(fillX - pw - sl, cy + hy);
                iconPath.close();
                fillPaint.setColor(withAlpha(c2, 0.99f));
                c.drawPath(iconPath, fillPaint);
                strokePaint.setStrokeWidth(dp(0.65f));
                strokePaint.setColor(rgba(255, 255, 255, 0.92f));
                c.drawLine(fillX + sl * 0.75f, cy - hy + dp(0.55f), fillX - sl * 0.75f, cy + hy - dp(0.55f), strokePaint);
                break;
            }
            case VOCALOID_PITCH: {
                float h = dp(1.8f);
                tmpRect.set(left, cy - h * 0.5f, right, cy + h * 0.5f);
                c.drawRoundRect(tmpRect, h * 0.5f, h * 0.5f, fillPaintWith(withAlpha(railBg, 0.45f)));
                if (ratio > 0.005f) {
                    float fw = Math.max(dp(2.5f), w * ratio);
                    fillPaint.setShader(getPillGradient(left, fw, withAlpha(c1, 0.96f), withAlpha(c2, 0.98f)));
                    tmpRect.set(left, cy - h * 0.5f, left + fw, cy + h * 0.5f);
                    c.drawRoundRect(tmpRect, h * 0.5f, h * 0.5f, fillPaint);
                    fillPaint.setShader(null);
                    fillPaint.setColor(withAlpha(c2, 0.98f));
                    c.drawCircle(left + fw, cy, dp(1.6f), fillPaint);
                    fillPaint.setColor(Color.WHITE);
                    c.drawCircle(left + fw, cy, dp(0.75f), fillPaint);
                }
                break;
            }
            case UTAU_WAVE: {
                float h = dp(1.8f);
                tmpRect.set(left, cy - h * 0.5f, right, cy + h * 0.5f);
                c.drawRoundRect(tmpRect, h * 0.5f, h * 0.5f, fillPaintWith(withAlpha(railBg, 0.50f)));
                if (ratio > 0.005f) {
                    float fw = Math.max(dp(2.5f), w * ratio);
                    fillPaint.setShader(getPillGradient(left, fw, withAlpha(c1, 0.98f), withAlpha(c2, 0.98f)));
                    tmpRect.set(left, cy - h * 0.5f, left + fw, cy + h * 0.5f);
                    c.drawRoundRect(tmpRect, h * 0.5f, h * 0.5f, fillPaint);
                    fillPaint.setShader(null);
                    float d = dp(1.8f);
                    drawTri(c, left + fw - d * 0.6f, cy - d, left + fw + d * 1.1f, cy, left + fw - d * 0.6f, cy + d, withAlpha(c2, 0.99f));
                }
                break;
            }
            case NERU_BEEP: {
                int count = 12;
                float gap = dp(1.1f);
                float segW = Math.max(dp(1.2f), (w - gap * (count - 1)) / count);
                float h = dp(1.8f);
                int lit = Math.round(ratio * count);
                for (int i = 0; i < count; i++) {
                    float sx = left + i * (segW + gap);
                    fillPaint.setColor(i < lit
                            ? withAlpha(i == lit - 1 ? c2 : c1, 0.96f)
                            : withAlpha(c1, 0.16f));
                    c.drawRect(sx, cy - h * 0.5f, sx + segW, cy + h * 0.5f, fillPaint);
                }
                break;
            }
            case JUDGMENT_CUT: {
                float h = dp(1.6f);
                tmpRect.set(left, cy - h * 0.5f, right, cy + h * 0.5f);
                c.drawRoundRect(tmpRect, dp(0.7f), dp(0.7f), fillPaintWith(withAlpha(railBg, 0.55f)));
                if (ratio > 0.005f) {
                    float fw = Math.max(dp(2.5f), w * ratio);
                    fillPaint.setShader(getPillGradient(left, fw, withAlpha(c1, 0.98f), withAlpha(c2, 0.98f)));
                    tmpRect.set(left, cy - h * 0.5f, left + fw, cy + h * 0.5f);
                    c.drawRoundRect(tmpRect, dp(0.7f), dp(0.7f), fillPaint);
                    fillPaint.setShader(null);
                    strokePaint.setStrokeWidth(dp(1.1f));
                    strokePaint.setColor(rgba(247, 252, 255, 0.98f));
                    c.drawLine(left + fw - dp(1.5f), cy + dp(1.8f), left + fw + dp(1.5f), cy - dp(1.8f), strokePaint);
                }
                break;
            }
            case STYLE_GAUGE: {
                float h = dp(1.8f);
                tmpRect.set(left, cy - h * 0.5f, right, cy + h * 0.5f);
                c.drawRoundRect(tmpRect, dp(0.8f), dp(0.8f), fillPaintWith(withAlpha(railBg, 0.55f)));
                if (ratio > 0.005f) {
                    float fw = Math.max(dp(2.5f), w * ratio);
                    fillPaint.setShader(getPillGradient(left, fw, withAlpha(c1, 0.98f), withAlpha(c2, 0.99f)));
                    tmpRect.set(left, cy - h * 0.5f, left + fw, cy + h * 0.5f);
                    c.drawRoundRect(tmpRect, dp(0.8f), dp(0.8f), fillPaint);
                    fillPaint.setShader(null);
                    float d = dp(1.75f);
                    drawTri(c, left + fw, cy - d, left + fw - d * 0.7f, cy, left + fw, cy + d, withAlpha(c1, 0.98f));
                    drawTri(c, left + fw, cy - d, left + fw, cy + d, left + fw + d * 0.7f, cy, withAlpha(c2, 0.99f));
                }
                break;
            }
            case WARP_TRAIL: {
                float h = dp(1.4f);
                c.drawRect(left, cy - h * 0.5f, right, cy + h * 0.5f, fillPaintWith(withAlpha(c1, 0.22f)));
                if (ratio > 0.005f) {
                    float fw = Math.max(dp(2.5f), w * ratio);
                    fillPaint.setShader(getPillGradient(left, fw, withAlpha(c2, 0.45f), withAlpha(c1, 0.98f)));
                    c.drawRect(left, cy - h * 0.5f, left + fw, cy + h * 0.5f, fillPaint);
                    fillPaint.setShader(null);
                    fillPaint.setColor(Color.WHITE);
                    c.drawCircle(left + fw, cy, dp(1.4f), fillPaint);
                }
                break;
            }
            case HYPER_WAVE: {
                float h = dp(1.4f);
                if (fillX < right - dp(1f)) {
                    tmpRect.set(fillX, cy - h * 0.5f, right, cy + h * 0.5f);
                    c.drawRoundRect(tmpRect, h * 0.5f, h * 0.5f, fillPaintWith(withAlpha(railBg, 0.45f)));
                }
                if (fillX > left + dp(1.5f)) {
                    float amp = ctx.media.playing ? dp(0.95f) : 0f;
                    float phase = (float) ((SystemClock.elapsedRealtime() - ctx.animStartMs) * 0.006);
                    strokePaint.setStrokeWidth(dp(1.45f));
                    strokePaint.setColor(withAlpha(c1, 0.96f));
                    wavePath.reset();
                    float x = left;
                    wavePath.moveTo(x, cy + amp * (float) Math.sin(-phase));
                    while (x < fillX) {
                        x = Math.min(fillX, x + dp(2.8f));
                        wavePath.lineTo(x, cy + amp * (float) Math.sin((x - left) / dp(4.0f) - phase));
                    }
                    c.drawPath(wavePath, strokePaint);
                }
                break;
            }
            case WA_VOICE_WAVE: {
                float h = dp(1.5f);
                tmpRect.set(left, cy - h * 0.5f, right, cy + h * 0.5f);
                c.drawRoundRect(tmpRect, h * 0.5f, h * 0.5f, fillPaintWith(withAlpha(railBg, 0.45f)));
                if (ratio > 0.005f) {
                    tmpRect.set(left, cy - h * 0.5f, Math.max(left + dp(2f), fillX), cy + h * 0.5f);
                    c.drawRoundRect(tmpRect, h * 0.5f, h * 0.5f, fillPaintWith(withAlpha(c1, 0.95f)));
                    fillPaint.setColor(withAlpha(c2, 0.98f));
                    c.drawCircle(fillX, cy, dp(1.55f), fillPaint);
                }
                break;
            }
            case ORNATE_RAIL:
            case MANA_BAR:
            case MOOD_BAR: {
                float h = dp(1.7f);
                tmpRect.set(left, cy - h * 0.5f, right, cy + h * 0.5f);
                c.drawRoundRect(tmpRect, h * 0.5f, h * 0.5f, fillPaintWith(withAlpha(railBg, 0.45f)));
                if (ratio > 0.005f) {
                    float fw = Math.max(dp(2.5f), w * ratio);
                    fillPaint.setShader(getPillGradient(left, fw, withAlpha(c2, 0.92f), withAlpha(c1, 0.98f)));
                    tmpRect.set(left, cy - h * 0.5f, left + fw, cy + h * 0.5f);
                    c.drawRoundRect(tmpRect, h * 0.5f, h * 0.5f, fillPaint);
                    fillPaint.setShader(null);
                    float d = dp(1.7f);
                    drawTri(c, left + fw, cy - d, left + fw - d * 0.7f, cy, left + fw, cy + d, withAlpha(c1, 0.98f));
                    drawTri(c, left + fw, cy - d, left + fw, cy + d, left + fw + d * 0.7f, cy, withAlpha(c2, 0.98f));
                }
                break;
            }
            case YT_RED_BAR:
            case HAIRLINE_TICK:
            case ANALOG_SCALE: {
                float h = dp(1.45f);
                tmpRect.set(left, cy - h * 0.5f, right, cy + h * 0.5f);
                c.drawRoundRect(tmpRect, h * 0.5f, h * 0.5f, fillPaintWith(withAlpha(railBg, 0.45f)));
                if (ratio > 0.005f) {
                    tmpRect.set(left, cy - h * 0.5f, Math.max(left + dp(2f), fillX), cy + h * 0.5f);
                    c.drawRoundRect(tmpRect, h * 0.5f, h * 0.5f, fillPaintWith(withAlpha(c1, 0.96f)));
                    fillPaint.setColor(th.progress == AppTheme.ProgressStyle.HAIRLINE_TICK ? Color.WHITE : withAlpha(c1, 0.99f));
                    c.drawCircle(fillX, cy, dp(1.35f), fillPaint);
                }
                break;
            }
            default: {
                // SMOOTH_GRADIENT, SOLID_SPOTIFY, TICKED, THICK_PILL, AERO_GLOSS, DISCORD_BAR
                float h = dp(1.65f);
                tmpRect.set(left, cy - h * 0.5f, right, cy + h * 0.5f);
                c.drawRoundRect(tmpRect, h * 0.5f, h * 0.5f, fillPaintWith(withAlpha(railBg, 0.42f)));
                if (ratio > 0.005f) {
                    float fw = Math.max(dp(2.5f), w * ratio);
                    fillPaint.setShader(getPillGradient(left, fw, withAlpha(c2, 0.92f), withAlpha(c1, 0.98f)));
                    tmpRect.set(left, cy - h * 0.5f, left + fw, cy + h * 0.5f);
                    c.drawRoundRect(tmpRect, h * 0.5f, h * 0.5f, fillPaint);
                    fillPaint.setShader(null);
                    fillPaint.setColor(th.isLight ? withAlpha(c1, 0.98f) : Color.WHITE);
                    c.drawCircle(left + fw, cy, dp(1.25f), fillPaint);
                }
                break;
            }
        }
    }
}