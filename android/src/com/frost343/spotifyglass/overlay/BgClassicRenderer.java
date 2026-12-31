package com.frost343.spotifyglass.overlay;

import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.LinearGradient;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.RadialGradient;
import android.graphics.RectF;
import android.graphics.Shader;
import android.graphics.Typeface;
import android.text.TextPaint;

import com.frost343.spotifyglass.AppPrefs;
import com.frost343.spotifyglass.AppTheme;
import com.frost343.spotifyglass.LiquidGlassOverlayView.Mode;

import static com.frost343.spotifyglass.overlay.OverlayDrawUtils.*;
final class BgClassicRenderer {
    private final OverlayRenderContext ctx;

    BgClassicRenderer(OverlayRenderContext ctx) {
        this.ctx = ctx;
    }

    private float dp(float v) { return ctx.dp(v); }
    private Paint fillPaintWith(int col) { return ctx.fillPaintWith(col); }
    private void drawTri(Canvas c, float x1, float y1, float x2, float y2, float x3, float y3, int col) {
        ctx.drawTri(c, x1, y1, x2, y2, x3, y3, col);
    }
    private Typeface tfRegular(AppTheme th) { return ctx.tfRegular(th); }
    private Typeface tfBold(AppTheme th) { return ctx.tfBold(th); }
    private float textDp(AppTheme th, float v) { return ctx.textDp(th, v); }

    boolean draw(Canvas canvas, float w, float h, float corner, AppTheme th, int c1, int c2,
                 float opNorm, float washOp, float glowOp, float panelOp, float texOp) {
        final Paint fillPaint = ctx.fillPaint;
        final Paint strokePaint = ctx.strokePaint;
        final TextPaint textPaint = ctx.textPaint;
        final RectF tmpRect = ctx.tmpRect;
        final RectF outerRect = ctx.outerRect;
        final Path iconPath = ctx.iconPath;
        final Path wavePath = ctx.wavePath;
        final Mode mode = ctx.mode;
        final AppPrefs prefs = ctx.prefs;
        final float pLeft = ctx.cardPlaqueLeftPx(th);
        final float pTop = ctx.cardPlaqueTopPx();
        final float pBot = ctx.cardPlaqueBottomPx();
        final float dTop = ctx.cardDockTopPx();
        final float dBot = ctx.cardDockBottomPx();
        final float cardH = ctx.cardHPx();
            if (th.bg == AppTheme.BgStyle.AURORA) {
                // iOS 26 Liquid Glass curved upper specular meniscus + hairline refraction + lower caustic bounce
                float sheenH = Math.max(dp(12f), h * 0.42f);
                float topSheenA = (th.isLight ? 0.30f : 0.11f) * lerp(0.55f, 1.0f, opNorm);
                fillPaint.setShader(new LinearGradient(
                        0f, 0f, 0f, sheenH,
                        new int[]{rgba(255, 255, 255, topSheenA), Color.TRANSPARENT},
                        null, Shader.TileMode.CLAMP
                ));
                canvas.drawRect(0f, 0f, w, sheenH, fillPaint);
                fillPaint.setShader(null);

                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.8f));
                strokePaint.setColor(rgba(255, 255, 255, th.isLight ? 0.56f : 0.26f));
                if (w > dp(24f)) {
                    canvas.drawLine(dp(10f), dp(1.5f), w - dp(10f), dp(1.5f), strokePaint);
                    strokePaint.setColor(withAlpha(c2, Math.min(0.45f, (th.isLight ? 0.22f : 0.20f) * glowOp)));
                    canvas.drawLine(dp(14f), h - dp(1.6f), w - dp(14f), h - dp(1.6f), strokePaint);
                }

                if (mode == Mode.CARD) {
                    drawAuroraPlaques(canvas, w, th, panelOp, pLeft, pTop, pBot, dTop, dBot);
                }
            } else if (th.bg == AppTheme.BgStyle.FROST_SLAB) {
                // Top architectural frost accent strip + crisp ice hairline beneath
                fillPaint.setColor(withAlpha(c1, 0.85f));
                tmpRect.set(dp(12f), dp(1.5f), w - dp(12f), dp(3.5f));
                canvas.drawRoundRect(tmpRect, dp(1f), dp(1f), fillPaint);
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.6f));
                strokePaint.setColor(rgba(236, 239, 244, 0.26f));
                canvas.drawLine(dp(18f), dp(4.3f), w - dp(18f), dp(4.3f), strokePaint);
                // Geometric Arctic snowflake prism bottom-right
                float scx = w - dp(18f), scy = h - dp(15f), hexR = dp(4.8f);
                strokePaint.setColor(withAlpha(c1, 0.14f * texOp));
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
                // Luminous ice-core center dot
                fillPaint.setColor(rgba(236, 239, 244, 0.42f * glowOp));
                canvas.drawCircle(scx, scy, dp(1.5f), fillPaint);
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
                if (mode == Mode.CARD) {
                    tmpRect.set(pLeft, pTop, w - dp(58f), pBot);
                    fillPaint.setColor(ctx.retintColor(rgba(46, 51, 64, Math.min(0.88f, 0.62f * panelOp)), lerpColor(Color.rgb(24, 28, 36), c1, 0.22f), 0.85f));
                    canvas.drawRoundRect(tmpRect, dp(4f), dp(4f), fillPaint);
                    strokePaint.setStrokeWidth(dp(0.75f));
                    strokePaint.setColor(withAlpha(c1, 0.26f));
                    canvas.drawRoundRect(tmpRect, dp(4f), dp(4f), strokePaint);
                    strokePaint.setColor(rgba(236, 239, 244, 0.24f));
                    canvas.drawLine(tmpRect.left + dp(5f), tmpRect.top + dp(0.7f), tmpRect.right - dp(5f), tmpRect.top + dp(0.7f), strokePaint);
                    fillPaint.setColor(withAlpha(c1, 0.90f));
                    canvas.drawRect(tmpRect.left + dp(0.8f), tmpRect.top + dp(3f), tmpRect.left + dp(2.8f), tmpRect.bottom - dp(3f), fillPaint);
                    // Tiny arctic ice diamond badge top-right of Row 1 plaque
                    float ix = tmpRect.right - dp(6.2f), iy = tmpRect.top + dp(5.8f), id = dp(2.0f);
                    drawTri(canvas, ix, iy - id, ix - id * 0.8f, iy, ix, iy + id, withAlpha(c1, 0.82f));
                    drawTri(canvas, ix, iy - id, ix, iy + id, ix + id * 0.8f, iy, rgba(236, 239, 244, 0.85f));

                    tmpRect.set(dp(6f), dTop, w - dp(6f), dBot);
                    fillPaint.setColor(ctx.retintColor(rgba(41, 48, 61, Math.min(0.86f, 0.56f * panelOp)), lerpColor(Color.rgb(22, 26, 34), c2, 0.22f), 0.85f));
                    canvas.drawRoundRect(tmpRect, dp(5f), dp(5f), fillPaint);
                    strokePaint.setColor(withAlpha(c1, 0.24f));
                    canvas.drawRoundRect(tmpRect, dp(5f), dp(5f), strokePaint);
                    strokePaint.setColor(rgba(236, 239, 244, 0.22f));
                    canvas.drawLine(tmpRect.left + dp(8f), tmpRect.top + dp(0.7f), tmpRect.right - dp(8f), tmpRect.top + dp(0.7f), strokePaint);
                }
            } else if (th.bg == AppTheme.BgStyle.VINYL_DECK) {
                // Ghosted vinyl grooves peeking from right edge + specular sheen + center label
                float vcx = w + dp(6f), vcy = h * 0.55f;
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.85f));
                strokePaint.setColor(rgba(255, 255, 255, 0.065f * texOp));
                for (float vr : new float[]{18f, 25f, 32f, 40f, 48f}) {
                    canvas.drawCircle(vcx, vcy, dp(vr), strokePaint);
                }
                // Gentle diagonal vinyl sheen
                strokePaint.setStrokeWidth(dp(5f));
                strokePaint.setColor(rgba(255, 255, 255, 0.032f * texOp));
                canvas.drawLine(vcx - dp(38f), vcy - dp(26f), vcx - dp(12f), vcy + dp(24f), strokePaint);
                // Center emerald vinyl label ring & spindle dot
                strokePaint.setStrokeWidth(dp(1.25f));
                strokePaint.setColor(withAlpha(c1, 0.18f * texOp));
                canvas.drawCircle(vcx, vcy, dp(12.5f), strokePaint);
                fillPaint.setColor(withAlpha(c1, 0.22f * glowOp));
                canvas.drawCircle(vcx - dp(5.5f), vcy, dp(2.0f), fillPaint);
                // Vertical Spotify Green active strip left edge
                float sh = Math.max(dp(8f), h * 0.40f);
                tmpRect.set(dp(1.2f), (h - sh) * 0.5f, dp(3.4f), (h + sh) * 0.5f);
                fillPaint.setColor(withAlpha(c1, 0.88f));
                canvas.drawRoundRect(tmpRect, dp(1.1f), dp(1.1f), fillPaint);
                if (mode == Mode.CARD) {
                    tmpRect.set(pLeft, pTop, w - dp(58f), pBot);
                    fillPaint.setColor(ctx.retintColor(rgba(20, 24, 21, Math.min(0.90f, 0.68f * panelOp)), lerpColor(Color.rgb(16, 18, 22), c1, 0.20f), 0.85f));
                    canvas.drawRoundRect(tmpRect, dp(6f), dp(6f), fillPaint);
                    strokePaint.setStrokeWidth(dp(0.8f));
                    strokePaint.setColor(withAlpha(c1, 0.26f));
                    canvas.drawRoundRect(tmpRect, dp(6f), dp(6f), strokePaint);
                    // Left emerald accent bar inside Row 1 plaque
                    fillPaint.setColor(withAlpha(c1, 0.90f));
                    canvas.drawRect(tmpRect.left + dp(0.9f), tmpRect.top + dp(3.5f), tmpRect.left + dp(2.7f), tmpRect.bottom - dp(3.5f), fillPaint);
                    strokePaint.setColor(withAlpha(c1, 0.72f));
                    strokePaint.setStrokeWidth(dp(1.0f));
                    float wx = tmpRect.right - dp(12f), wy = tmpRect.top + dp(6f);
                    float[] wLens = new float[]{7.5f, 6f, 4.5f};
                    for (int i = 0; i < 3; i++) {
                        float yy = wy + i * dp(2.1f);
                        canvas.drawLine(wx, yy + dp(0.4f), wx + dp(wLens[i]), yy - dp(0.4f), strokePaint);
                    }

                    tmpRect.set(dp(6f), dTop, w - dp(6f), dBot);
                    fillPaint.setColor(ctx.retintColor(rgba(13, 18, 15, Math.min(0.92f, 0.78f * panelOp)), lerpColor(Color.rgb(12, 14, 18), c2, 0.20f), 0.85f));
                    canvas.drawRoundRect(tmpRect, dp(8f), dp(8f), fillPaint);
                    // Subtle play underglow behind Play button
                    fillPaint.setColor(withAlpha(c1, Math.min(0.32f, 0.13f * glowOp)));
                    canvas.drawCircle(dp(53.5f), (dTop + dBot) * 0.5f, dp(15f), fillPaint);
                    strokePaint.setStrokeWidth(dp(0.8f));
                    strokePaint.setColor(withAlpha(c1, 0.24f));
                    canvas.drawRoundRect(tmpRect, dp(8f), dp(8f), strokePaint);
                    // Subtle metallic top specular hairline
                    strokePaint.setColor(rgba(255, 255, 255, 0.14f));
                    canvas.drawLine(tmpRect.left + dp(10f), tmpRect.top + dp(0.7f), tmpRect.right - dp(10f), tmpRect.top + dp(0.7f), strokePaint);
                }
            } else if (th.bg == AppTheme.BgStyle.HORIZON) {
                // Iconic sliced retro synthwave sun with TRUE transparent gaps (anchored to card height)
                float sunAnchorH = (mode == Mode.PILL) ? h : cardH;
                float scx = w * 0.80f, scy = sunAnchorH * 0.42f;
                float sr = Math.min(dp(18f), sunAnchorH * 0.34f);
                int sunSave = canvas.save();
                iconPath.reset();
                iconPath.addCircle(scx, scy, sr, Path.Direction.CW);
                canvas.clipPath(iconPath);
                fillPaint.setShader(new LinearGradient(
                        scx, scy - sr, scx, scy + sr,
                        new int[]{
                                ctx.retintColor(rgba(255, 214, 92, Math.min(0.78f, 0.42f * glowOp)), withAlpha(c2, Math.min(0.78f, 0.42f * glowOp)), 0.88f),
                                withAlpha(c1, Math.min(0.72f, 0.36f * glowOp)),
                                ctx.retintColor(rgba(232, 62, 140, Math.min(0.68f, 0.32f * glowOp)), withAlpha(c2, Math.min(0.68f, 0.32f * glowOp)), 0.88f)
                        },
                        new float[]{0f, 0.55f, 1f}, Shader.TileMode.CLAMP
                ));
                float bandTop = scy - sr;
                float[] cutStarts = new float[]{0.14f, 0.35f, 0.56f, 0.77f};
                float[] cutHeights = new float[]{1.1f, 1.5f, 2.0f, 2.5f};
                for (int i = 0; i < 4; i++) {
                    float cutY = scy + sr * cutStarts[i];
                    if (cutY > bandTop) {
                        canvas.drawRect(scx - sr - dp(1f), bandTop, scx + sr + dp(1f), cutY, fillPaint);
                    }
                    bandTop = cutY + dp(cutHeights[i]);
                }
                if (scy + sr > bandTop) {
                    canvas.drawRect(scx - sr - dp(1f), bandTop, scx + sr + dp(1f), scy + sr, fillPaint);
                }
                fillPaint.setShader(null);
                canvas.restoreToCount(sunSave);

                // Perspective neon horizon grid bottom strip + distant twilight mountain ridge silhouette
                float gridH = (mode == Mode.PILL) ? dp(8f) : dp(16f);
                float gy0 = Math.max(h * 0.5f, h - gridH);
                if (mode != Mode.PILL) {
                    float mPeak = dp(8.5f);
                    iconPath.reset();
                    iconPath.moveTo(0f, gy0);
                    iconPath.lineTo(w * 0.14f, gy0 - mPeak * 0.65f);
                    iconPath.lineTo(w * 0.28f, gy0 - mPeak * 0.20f);
                    iconPath.lineTo(w * 0.44f, gy0 - mPeak);
                    iconPath.lineTo(w * 0.60f, gy0 - mPeak * 0.25f);
                    iconPath.lineTo(w * 0.76f, gy0 - mPeak * 0.72f);
                    iconPath.lineTo(w * 0.90f, gy0 - mPeak * 0.30f);
                    iconPath.lineTo(w, gy0);
                    iconPath.close();
                    fillPaint.setColor(rgba(22, 11, 24, Math.min(0.68f, 0.36f * washOp)));
                    canvas.drawPath(iconPath, fillPaint);
                }
                strokePaint.setStrokeWidth(dp(0.95f));
                strokePaint.setShader(new LinearGradient(
                        0f, gy0, w, gy0,
                        new int[]{withAlpha(c1, 0.42f * glowOp), withAlpha(c2, 0.52f * glowOp), withAlpha(c1, 0.42f * glowOp)},
                        new float[]{0f, 0.5f, 1f}, Shader.TileMode.CLAMP
                ));
                canvas.drawLine(0f, gy0, w, gy0, strokePaint);
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.65f));
                strokePaint.setColor(withAlpha(c1, 0.14f * texOp));
                canvas.drawLine(0f, gy0 + gridH * 0.38f, w, gy0 + gridH * 0.38f, strokePaint);
                canvas.drawLine(0f, gy0 + gridH * 0.72f, w, gy0 + gridH * 0.72f, strokePaint);
                for (int i = -3; i <= 3; i++) {
                    float topX = w * 0.5f + i * (w * 0.08f);
                    float botX = w * 0.5f + i * (w * 0.20f);
                    canvas.drawLine(topX, gy0, botX, h, strokePaint);
                }
                if (mode == Mode.CARD) {
                    tmpRect.set(pLeft, pTop, w - dp(58f), pBot);
                    fillPaint.setColor(ctx.retintColor(rgba(36, 18, 28, Math.min(0.86f, 0.56f * panelOp)), lerpColor(Color.rgb(20, 16, 26), c1, 0.24f), 0.85f));
                    canvas.drawRoundRect(tmpRect, dp(8f), dp(8f), fillPaint);
                    strokePaint.setStrokeWidth(dp(0.8f));
                    strokePaint.setColor(withAlpha(c1, 0.38f));
                    canvas.drawRoundRect(tmpRect, dp(8f), dp(8f), strokePaint);
                    strokePaint.setColor(withAlpha(c2, 0.44f));
                    canvas.drawLine(tmpRect.left + dp(8f), tmpRect.top + dp(0.7f), tmpRect.right - dp(8f), tmpRect.top + dp(0.7f), strokePaint);

                    // Row 3 Synthwave Glass Dock
                    tmpRect.set(dp(6f), dTop, w - dp(6f), dBot);
                    fillPaint.setColor(ctx.retintColor(rgba(30, 14, 24, Math.min(0.86f, 0.56f * panelOp)), lerpColor(Color.rgb(18, 14, 24), c2, 0.24f), 0.85f));
                    canvas.drawRoundRect(tmpRect, dp(10f), dp(10f), fillPaint);
                    strokePaint.setColor(withAlpha(c1, 0.32f));
                    canvas.drawRoundRect(tmpRect, dp(10f), dp(10f), strokePaint);
                    strokePaint.setShader(new LinearGradient(
                            tmpRect.left, tmpRect.top, tmpRect.right, tmpRect.top,
                            withAlpha(c1, 0.46f), withAlpha(c2, 0.54f), Shader.TileMode.CLAMP
                    ));
                    canvas.drawLine(tmpRect.left + dp(10f), tmpRect.top + dp(0.7f), tmpRect.right - dp(10f), tmpRect.top + dp(0.7f), strokePaint);
                    strokePaint.setShader(null);
                }
            } else if (th.bg == AppTheme.BgStyle.STEALTH) {
                // Top-center monochrome laser telemetry bar
                fillPaint.setShader(null);
                fillPaint.setColor(rgba(255, 255, 255, 0.44f));
                tmpRect.set(w * 0.5f - dp(16f), dp(1.4f), w * 0.5f + dp(16f), dp(2.4f));
                canvas.drawRoundRect(tmpRect, dp(0.5f), dp(0.5f), fillPaint);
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
                if (mode == Mode.CARD) {
                    tmpRect.set(pLeft, pTop, w - dp(58f), pBot);
                    fillPaint.setColor(ctx.retintColor(rgba(14, 16, 22, Math.min(0.78f, 0.44f * panelOp)), lerpColor(Color.rgb(12, 14, 20), c1, 0.18f), 0.85f));
                    canvas.drawRoundRect(tmpRect, dp(3f), dp(3f), fillPaint);
                    strokePaint.setStrokeWidth(dp(0.7f));
                    strokePaint.setColor(ctx.retintColor(rgba(255, 255, 255, 0.16f), withAlpha(c1, 0.30f), 0.85f));
                    canvas.drawRoundRect(tmpRect, dp(3f), dp(3f), strokePaint);
                    fillPaint.setColor(withAlpha(c1, 0.90f));
                    canvas.drawCircle(tmpRect.right - dp(5f), tmpRect.top + dp(5f), dp(1.25f), fillPaint);

                    tmpRect.set(dp(6f), dTop, w - dp(6f), dBot);
                    fillPaint.setColor(ctx.retintColor(rgba(10, 12, 18, Math.min(0.80f, 0.48f * panelOp)), lerpColor(Color.rgb(10, 12, 18), c2, 0.18f), 0.85f));
                    canvas.drawRoundRect(tmpRect, dp(3f), dp(3f), fillPaint);
                    strokePaint.setColor(ctx.retintColor(rgba(255, 255, 255, 0.14f), withAlpha(c1, 0.28f), 0.85f));
                    canvas.drawRoundRect(tmpRect, dp(3f), dp(3f), strokePaint);
                    // Precision corner ticks on Row 3 dock
                    strokePaint.setColor(withAlpha(c1, 0.56f));
                    float tk = dp(4.5f);
                    canvas.drawLine(tmpRect.left + dp(1.2f), tmpRect.top + dp(1.2f), tmpRect.left + dp(1.2f) + tk, tmpRect.top + dp(1.2f), strokePaint);
                    canvas.drawLine(tmpRect.right - dp(1.2f) - tk, tmpRect.bottom - dp(1.2f), tmpRect.right - dp(1.2f), tmpRect.bottom - dp(1.2f), strokePaint);
                }
            } else if (th.bg == AppTheme.BgStyle.BENTO) {
                // 3 Catppuccin pastel macOS window dots with highlight dots + thin pastel bar underneath
                int[] dotCols = new int[]{
                        rgba(243, 139, 168, 0.92f),
                        rgba(250, 179, 135, 0.92f),
                        rgba(166, 227, 161, 0.92f)
                };
                float dcx = w * 0.5f, dcy = dp(4.5f);
                fillPaint.setShader(null);
                for (int i = 0; i < 3; i++) {
                    float dx = dcx + (i - 1) * dp(5.5f);
                    fillPaint.setColor(dotCols[i]);
                    canvas.drawCircle(dx, dcy, dp(1.75f), fillPaint);
                    fillPaint.setColor(rgba(255, 255, 255, 0.55f));
                    canvas.drawCircle(dx - dp(0.45f), dcy - dp(0.45f), dp(0.45f), fillPaint);
                }
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.7f));
                strokePaint.setColor(withAlpha(c1, 0.28f));
                canvas.drawLine(dcx - dp(11f), dp(7.6f), dcx + dp(11f), dp(7.6f), strokePaint);
                if (mode == Mode.CARD) {
                    // Cozy #181825 Row 1 Bento sub-card with left pastel accent bar & 2 pastel pips
                    tmpRect.set(pLeft, pTop, w - dp(58f), pBot);
                    fillPaint.setColor(ctx.retintColor(rgba(24, 24, 37, Math.min(0.86f, 0.56f * panelOp)), lerpColor(Color.rgb(20, 20, 32), c1, 0.22f), 0.85f));
                    canvas.drawRoundRect(tmpRect, dp(9f), dp(9f), fillPaint);
                    strokePaint.setStrokeWidth(dp(0.8f));
                    strokePaint.setColor(withAlpha(c1, 0.30f));
                    canvas.drawRoundRect(tmpRect, dp(9f), dp(9f), strokePaint);
                    fillPaint.setColor(withAlpha(c1, 0.88f));
                    canvas.drawRoundRect(tmpRect.left + dp(1.2f), tmpRect.top + dp(5f), tmpRect.left + dp(3.0f), tmpRect.bottom - dp(5f), dp(0.9f), dp(0.9f), fillPaint);
                    fillPaint.setColor(ctx.retintColor(rgba(245, 194, 231, 0.88f), withAlpha(c1, 0.88f), 0.88f));
                    canvas.drawCircle(tmpRect.right - dp(9.5f), tmpRect.top + dp(5.5f), dp(1.25f), fillPaint);
                    fillPaint.setColor(withAlpha(c2, 0.88f));
                    canvas.drawCircle(tmpRect.right - dp(5.2f), tmpRect.top + dp(5.5f), dp(1.25f), fillPaint);

                    // Matching cozy Row 3 Pastel Bento Dock with c1 -> c2 top highlight
                    tmpRect.set(dp(6f), dTop, w - dp(6f), dBot);
                    fillPaint.setColor(ctx.retintColor(rgba(24, 24, 37, Math.min(0.86f, 0.54f * panelOp)), lerpColor(Color.rgb(20, 20, 32), c2, 0.22f), 0.85f));
                    canvas.drawRoundRect(tmpRect, dp(12f), dp(12f), fillPaint);
                    strokePaint.setColor(withAlpha(c2, 0.28f));
                    canvas.drawRoundRect(tmpRect, dp(12f), dp(12f), strokePaint);
                    strokePaint.setShader(new LinearGradient(
                            tmpRect.left, tmpRect.top, tmpRect.right, tmpRect.top,
                            withAlpha(c1, 0.48f), withAlpha(c2, 0.48f), Shader.TileMode.CLAMP
                    ));
                    canvas.drawLine(tmpRect.left + dp(12f), tmpRect.top + dp(0.75f), tmpRect.right - dp(12f), tmpRect.top + dp(0.75f), strokePaint);
                    strokePaint.setShader(null);
                }
            } else if (th.bg == AppTheme.BgStyle.HYPER_OS) {
                // Super Island upper optical sheen + active orange left pill strip
                float sheenH = Math.max(dp(10f), h * 0.36f);
                fillPaint.setShader(new LinearGradient(
                        0f, 0f, 0f, sheenH,
                        new int[]{rgba(255, 255, 255, 0.08f * lerp(0.55f, 1.0f, opNorm)), Color.TRANSPARENT},
                        null, Shader.TileMode.CLAMP
                ));
                canvas.drawRect(0f, 0f, w, sheenH, fillPaint);
                fillPaint.setShader(null);
                float sh = Math.max(dp(8f), h * 0.36f);
                tmpRect.set(dp(1.4f), (h - sh) * 0.5f, dp(3.4f), (h + sh) * 0.5f);
                fillPaint.setColor(withAlpha(c1, 0.90f));
                canvas.drawRoundRect(tmpRect, dp(1.0f), dp(1.0f), fillPaint);

                if (mode == Mode.CARD) {
                    // Row 1 Control Center glass card + live accent mini-pill
                    tmpRect.set(pLeft, pTop, w - dp(58f), pBot);
                    fillPaint.setColor(rgba(255, 255, 255, Math.min(0.26f, 0.08f * panelOp)));
                    canvas.drawRoundRect(tmpRect, dp(10f), dp(10f), fillPaint);
                    strokePaint.setShader(null);
                    strokePaint.setStrokeWidth(dp(0.8f));
                    strokePaint.setColor(rgba(255, 255, 255, 0.14f));
                    canvas.drawRoundRect(tmpRect, dp(10f), dp(10f), strokePaint);
                    fillPaint.setColor(withAlpha(c1, 0.92f));
                    canvas.drawRoundRect(tmpRect.right - dp(12f), tmpRect.top + dp(4.5f), tmpRect.right - dp(4.5f), tmpRect.top + dp(6.8f), dp(1.15f), dp(1.15f), fillPaint);

                    // HyperOS Control Center bottom pill-dock framing playback controls
                    tmpRect.set(dp(6f), dTop, w - dp(6f), dBot);
                    fillPaint.setColor(rgba(255, 255, 255, Math.min(0.26f, 0.09f * panelOp)));
                    canvas.drawRoundRect(tmpRect, dp(15f), dp(15f), fillPaint);
                    strokePaint.setColor(withAlpha(c1, 0.26f));
                    canvas.drawRoundRect(tmpRect, dp(15f), dp(15f), strokePaint);
                    strokePaint.setColor(rgba(255, 255, 255, 0.24f));
                    canvas.drawLine(tmpRect.left + dp(14f), tmpRect.top + dp(0.75f), tmpRect.right - dp(14f), tmpRect.top + dp(0.75f), strokePaint);
                }
            } else {
                return false;
            }
        return true;
    }

    private void drawAuroraPlaques(Canvas canvas, float w, AppTheme th, float panelOp,
                                   float pLeft, float pTop, float pBot, float dTop, float dBot) {
        final Paint fillPaint = ctx.fillPaint;
        final Paint strokePaint = ctx.strokePaint;
        final RectF tmpRect = ctx.tmpRect;
        fillPaint.setShader(null);
        strokePaint.setShader(null);
        // Row 1 Liquid Glass translucent plaque
        tmpRect.set(pLeft, pTop, w - dp(58f), pBot);
        fillPaint.setColor(th.isLight
                ? rgba(255, 255, 255, Math.min(0.75f, 0.38f * panelOp))
                : rgba(255, 255, 255, Math.min(0.24f, 0.065f * panelOp)));
        canvas.drawRoundRect(tmpRect, dp(9f), dp(9f), fillPaint);
        strokePaint.setStrokeWidth(dp(0.75f));
        strokePaint.setColor(th.isLight ? rgba(255, 255, 255, 0.58f) : rgba(255, 255, 255, 0.14f));
        canvas.drawRoundRect(tmpRect, dp(9f), dp(9f), strokePaint);
        strokePaint.setColor(rgba(255, 255, 255, th.isLight ? 0.72f : 0.22f));
        canvas.drawLine(tmpRect.left + dp(8f), tmpRect.top + dp(0.7f), tmpRect.right - dp(8f), tmpRect.top + dp(0.7f), strokePaint);

        // Floating Row 3 Liquid Glass control dock
        tmpRect.set(dp(6f), dTop, w - dp(6f), dBot);
        fillPaint.setColor(th.isLight
                ? rgba(255, 255, 255, Math.min(0.80f, 0.44f * panelOp))
                : rgba(14, 18, 28, Math.min(0.78f, 0.38f * panelOp)));
        canvas.drawRoundRect(tmpRect, dp(12f), dp(12f), fillPaint);
        strokePaint.setColor(th.isLight ? rgba(255, 255, 255, 0.62f) : rgba(255, 255, 255, 0.16f));
        canvas.drawRoundRect(tmpRect, dp(12f), dp(12f), strokePaint);
        strokePaint.setColor(rgba(255, 255, 255, th.isLight ? 0.78f : 0.26f));
        canvas.drawLine(tmpRect.left + dp(12f), tmpRect.top + dp(0.7f), tmpRect.right - dp(12f), tmpRect.top + dp(0.7f), strokePaint);
    }
}
