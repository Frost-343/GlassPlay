package com.frost343.spotifyglass.overlay;

import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.LinearGradient;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.RectF;
import android.graphics.Shader;
import android.os.SystemClock;

import com.frost343.spotifyglass.AppTheme;
import com.frost343.spotifyglass.MediaState;

import static com.frost343.spotifyglass.overlay.OverlayDrawUtils.*;

/**
 * Renders the Astral Express (WARP_TRAIL) animated train progress bar with cached gradients.
 */
final class OverlayWarpProgressRenderer {
    private final OverlayRenderContext ctx;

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

    OverlayWarpProgressRenderer(OverlayRenderContext ctx) {
        this.ctx = ctx;
    }

    private float dp(float v) { return ctx.dp(v); }
    private Paint fillPaintWith(int col) { return ctx.fillPaintWith(col); }
    private void drawTri(Canvas c, float x1, float y1, float x2, float y2, float x3, float y3, int col) {
        ctx.drawTri(c, x1, y1, x2, y2, x3, y3, col);
    }

    void drawWarpTrail(Canvas c, AppTheme th, int c1, int c2, float ratio, float rcy) {
        final Paint fillPaint = ctx.fillPaint;
        final Paint strokePaint = ctx.strokePaint;
        final RectF tmpRect = ctx.tmpRect;
        final RectF rProgress = ctx.rProgress;
        final Path iconPath = ctx.iconPath;
        final MediaState media = ctx.media;
        final long animStartMs = ctx.animStartMs;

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
    }
}