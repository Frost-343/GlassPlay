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
final class BgGamingRenderer {
    private final OverlayRenderContext ctx;

    BgGamingRenderer(OverlayRenderContext ctx) {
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
            if (th.bg == AppTheme.BgStyle.ZZZ_STREET) {
                // Subtle CRT scanlines (scrolling top caution tape & blinking REC LED draw live in OverlayBackgroundRenderer)
                fillPaint.setShader(null);
                fillPaint.setColor(rgba(255, 255, 255, 0.028f * texOp));
                for (float sy = dp(6.5f); sy < h; sy += dp(3.2f)) {
                    canvas.drawRect(dp(1f), sy, w - dp(1f), sy + dp(0.75f), fillPaint);
                }
                // 45° ZZZ comic halftone dot clusters in bottom-left & top-right corners
                int htC1 = withAlpha(c1, 0.08f * texOp);
                int htWh = rgba(255, 255, 255, 0.045f * texOp);
                float htStep = dp(4.5f);
                for (int r = 0; r < 4; r++) {
                    int cnt = 4 - r;
                    for (int ci = 0; ci < cnt; ci++) {
                        float rad = Math.max(dp(0.5f), dp(1.15f - (r + ci) * 0.12f));
                        fillPaint.setColor(((r + ci) % 2 == 0) ? htC1 : htWh);
                        // Bottom-left cluster
                        float lx = dp(7.5f) + ci * htStep + (r * 0.5f * htStep);
                        float ly = h - dp(7.5f) - r * htStep * 0.85f;
                        canvas.drawCircle(lx, ly, rad, fillPaint);
                        // Top-right cluster
                        float rx = w - dp(7.5f) - ci * htStep - (r * 0.5f * htStep);
                        float ry = dp(9.5f) + r * htStep * 0.85f;
                        canvas.drawCircle(rx, ry, rad, fillPaint);
                    }
                }
                // 4 industrial Phillips corner bolts (corner-safe inset)
                float bIns = Math.max(dp(5.5f), corner * 0.45f);
                float[] bxs = new float[]{bIns, w - bIns};
                float[] bys = new float[]{Math.max(dp(8.0f), bIns + dp(2.2f)), h - bIns};
                strokePaint.setShader(null);
                for (float bx : bxs) {
                    for (float by : bys) {
                        fillPaint.setColor(rgba(46, 48, 54, 0.92f));
                        canvas.drawCircle(bx, by, dp(2.0f), fillPaint);
                        strokePaint.setStrokeWidth(dp(0.65f));
                        strokePaint.setColor(withAlpha(c1, 0.85f));
                        canvas.drawLine(bx - dp(1.1f), by, bx + dp(1.1f), by, strokePaint);
                        canvas.drawLine(bx, by - dp(1.1f), bx, by + dp(1.1f), strokePaint);
                    }
                }
                // Recessed CRT monitor screen framing Row 1 & street-punk bottom deck
                if (mode == Mode.CARD) {
                    // Subtle 3×2 HDD TV-Array watermark on right background
                    float tvW = dp(8.2f), tvH = dp(5.8f), tvGap = dp(1.8f);
                    float tvX0 = w - dp(36f);
                    float tvY0 = Math.min(pBot + dp(3f), dTop - dp(17f));
                    if (tvY0 > dp(15f)) {
                        strokePaint.setStrokeWidth(dp(0.7f));
                        int tvBase = rgba(242, 242, 250, 0.06f * texOp);
                        int tvC1 = withAlpha(c1, 0.11f * texOp);
                        int tvC2 = withAlpha(c2, 0.11f * texOp);
                        for (int row = 0; row < 2; row++) {
                            for (int col = 0; col < 3; col++) {
                                int idx = row * 3 + col;
                                float tx0 = tvX0 + col * (tvW + tvGap);
                                float ty0 = tvY0 + row * (tvH + tvGap);
                                tmpRect.set(tx0, ty0, tx0 + tvW, ty0 + tvH);
                                strokePaint.setColor(idx == 1 ? tvC1 : (idx == 5 ? tvC2 : tvBase));
                                canvas.drawRoundRect(tmpRect, dp(1.2f), dp(1.2f), strokePaint);
                                if (idx == 1 || idx == 5) {
                                    fillPaint.setColor(withAlpha(idx == 1 ? c1 : c2, 0.06f * texOp));
                                    tmpRect.set(tx0 + dp(1.2f), ty0 + dp(1.2f), tx0 + tvW - dp(1.2f), ty0 + tvH - dp(1.2f));
                                    canvas.drawRoundRect(tmpRect, dp(0.7f), dp(0.7f), fillPaint);
                                }
                            }
                        }
                    }

                    // Row 1 Random Play CRT Monitor Plaque with jet-black comic hard-shadow
                    tmpRect.set(pLeft + dp(1.8f), pTop + dp(1.8f), w - dp(58f) + dp(1.8f), pBot + dp(1.8f));
                    fillPaint.setColor(rgba(0, 0, 0, 0.72f));
                    canvas.drawRoundRect(tmpRect, dp(4f), dp(4f), fillPaint);

                    tmpRect.set(pLeft, pTop, w - dp(58f), pBot);
                    fillPaint.setColor(ctx.retintColor(rgba(8, 8, 10, Math.min(0.92f, 0.82f * panelOp)), lerpColor(Color.rgb(10, 10, 16), c1, 0.18f), 0.85f));
                    canvas.drawRoundRect(tmpRect, dp(4f), dp(4f), fillPaint);
                    strokePaint.setStrokeWidth(dp(1.1f));
                    strokePaint.setColor(withAlpha(c1, 0.82f));
                    canvas.drawRoundRect(tmpRect, dp(4f), dp(4f), strokePaint);
                    // 3 staggered VHS signal bars (▎▌▊) left of REC ● LED
                    fillPaint.setColor(withAlpha(c1, 0.74f));
                    for (int i = 0; i < 3; i++) {
                        float bh = dp(2.0f + i * 1.2f);
                        float bx = w - dp(74f) + i * dp(2.3f);
                        float byBot = pTop + dp(6.8f);
                        canvas.drawRect(bx, byBot - bh, bx + dp(1.4f), byBot, fillPaint);
                    }

                    // Eous / Bangboo #01 CRT Badge in safe top-right pocket (mirrors Mythic minimap)
                    float mx = w - dp(28f), my = dp(31f), ms = dp(16f);
                    float k = 16f / 18f;
                    tmpRect.set(mx + dp(1.1f), my + dp(1.1f), mx + ms + dp(1.1f), my + ms + dp(1.1f));
                    fillPaint.setColor(rgba(0, 0, 0, 0.72f));
                    canvas.drawRoundRect(tmpRect, dp(3.1f), dp(3.1f), fillPaint);
                    tmpRect.set(mx, my, mx + ms, my + ms);
                    fillPaint.setColor(rgba(10, 10, 15, 0.92f));
                    canvas.drawRoundRect(tmpRect, dp(3.1f), dp(3.1f), fillPaint);
                    strokePaint.setStrokeWidth(dp(0.85f));
                    strokePaint.setColor(withAlpha(c1, 0.82f));
                    canvas.drawRoundRect(tmpRect, dp(3.1f), dp(3.1f), strokePaint);
                    float bcx = mx + ms * 0.5f, bcy = my + ms * 0.58f;
                    // Tilted black rabbit ears + acid-lime inner triangles
                    fillPaint.setColor(rgba(23, 23, 28, 0.98f));
                    iconPath.reset();
                    iconPath.moveTo(bcx - dp(4.8f * k), bcy - dp(1.4f * k));
                    iconPath.lineTo(bcx - dp(6.6f * k), my + dp(1.9f));
                    iconPath.lineTo(bcx - dp(1.4f * k), bcy - dp(2.8f * k));
                    iconPath.close();
                    canvas.drawPath(iconPath, fillPaint);
                    iconPath.reset();
                    iconPath.moveTo(bcx + dp(4.8f * k), bcy - dp(1.4f * k));
                    iconPath.lineTo(bcx + dp(6.6f * k), my + dp(1.9f));
                    iconPath.lineTo(bcx + dp(1.4f * k), bcy - dp(2.8f * k));
                    iconPath.close();
                    canvas.drawPath(iconPath, fillPaint);
                    fillPaint.setColor(withAlpha(c1, 0.86f));
                    iconPath.reset();
                    iconPath.moveTo(bcx - dp(4.1f * k), bcy - dp(2.1f * k));
                    iconPath.lineTo(bcx - dp(5.4f * k), my + dp(3.2f));
                    iconPath.lineTo(bcx - dp(2.5f * k), bcy - dp(3.0f * k));
                    iconPath.close();
                    canvas.drawPath(iconPath, fillPaint);
                    iconPath.reset();
                    iconPath.moveTo(bcx + dp(4.1f * k), bcy - dp(2.1f * k));
                    iconPath.lineTo(bcx + dp(5.4f * k), my + dp(3.2f));
                    iconPath.lineTo(bcx + dp(2.5f * k), bcy - dp(3.0f * k));
                    iconPath.close();
                    canvas.drawPath(iconPath, fillPaint);
                    // Head visor oval + glowing c1 eyes + white glint + bold c2 scarf band
                    tmpRect.set(bcx - dp(5.1f * k), bcy - dp(4.0f * k), bcx + dp(5.1f * k), bcy + dp(4.0f * k));
                    fillPaint.setColor(rgba(5, 5, 8, 0.98f));
                    canvas.drawOval(tmpRect, fillPaint);
                    strokePaint.setStrokeWidth(dp(0.6f));
                    strokePaint.setColor(rgba(72, 76, 86, 0.72f));
                    canvas.drawOval(tmpRect, strokePaint);
                    for (float exOff : new float[]{-dp(2.15f * k), dp(2.15f * k)}) {
                        fillPaint.setColor(withAlpha(c1, 0.98f));
                        tmpRect.set(bcx + exOff - dp(1.15f * k), bcy - dp(1.85f * k), bcx + exOff + dp(1.15f * k), bcy + dp(1.05f * k));
                        canvas.drawOval(tmpRect, fillPaint);
                        fillPaint.setColor(rgba(255, 255, 255, 0.92f));
                        canvas.drawCircle(bcx + exOff - dp(0.35f * k), bcy - dp(0.95f * k), dp(0.42f * k), fillPaint);
                    }
                    tmpRect.set(bcx - dp(5.4f * k), my + ms - dp(4.3f * k), bcx + dp(5.4f * k), my + ms - dp(1.7f * k));
                    fillPaint.setColor(withAlpha(c2, 0.96f));
                    canvas.drawRoundRect(tmpRect, dp(1.0f), dp(1.0f), fillPaint);

                    // Row 3 Street-Punk Control Deck with comic hard-shadow & decibel scale ticks
                    tmpRect.set(dp(6f) + dp(1.8f), dTop + dp(1.8f), w - dp(6f) + dp(1.8f), dBot + dp(1.8f));
                    fillPaint.setColor(rgba(0, 0, 0, 0.72f));
                    canvas.drawRoundRect(tmpRect, dp(6f), dp(6f), fillPaint);

                    tmpRect.set(dp(6f), dTop, w - dp(6f), dBot);
                    fillPaint.setColor(ctx.retintColor(rgba(23, 23, 26, Math.min(0.94f, 0.88f * panelOp)), lerpColor(Color.rgb(16, 16, 22), c2, 0.20f), 0.85f));
                    canvas.drawRoundRect(tmpRect, dp(6f), dp(6f), fillPaint);
                    strokePaint.setStrokeWidth(dp(1.15f));
                    strokePaint.setColor(withAlpha(c1, 0.72f));
                    canvas.drawRoundRect(tmpRect, dp(6f), dp(6f), strokePaint);
                    // Top decibel scale micro-ticks
                    strokePaint.setStrokeWidth(dp(0.75f));
                    strokePaint.setColor(withAlpha(c1, 0.38f));
                    int di = 0;
                    for (float dx = tmpRect.left + dp(10f); dx < tmpRect.right - dp(10f); dx += dp(7.5f), di++) {
                        float thk = (di % 4 == 0) ? dp(2.4f) : dp(1.3f);
                        canvas.drawLine(dx, tmpRect.top + dp(1.1f), dx, tmpRect.top + dp(1.1f) + thk, strokePaint);
                    }
                    // 3 bold slanted chevron slashes (///) near bottom-right
                    strokePaint.setColor(withAlpha(c2, 0.90f));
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
                strokePaint.setColor(withAlpha(c1, 0.18f * texOp));
                tmpRect.set(w * 0.34f, -h * 0.50f, w * 1.30f, h * 1.20f);
                canvas.drawOval(tmpRect, strokePaint);
                strokePaint.setColor(withAlpha(c2, 0.15f * texOp));
                tmpRect.set(w * 0.13f, h * 0.16f, w * 1.23f, h * 1.60f);
                canvas.drawOval(tmpRect, strokePaint);
                // Glowing golden orbital bead
                fillPaint.setShader(null);
                fillPaint.setColor(withAlpha(c1, 0.92f));
                canvas.drawCircle(w * 0.54f, h * 0.15f, dp(1.5f), fillPaint);
                // Constellation network
                float[][] nodes = new float[][]{
                        {w * 0.64f, Math.max(dp(6f), h * 0.22f)},
                        {w * 0.72f, Math.max(dp(5f), h * 0.14f)},
                        {w * 0.81f, Math.max(dp(8f), h * 0.26f)},
                        {w * 0.88f, Math.max(dp(6f), h * 0.18f)},
                        {w * 0.93f, Math.max(dp(10f), h * 0.34f)}
                };
                strokePaint.setStrokeWidth(dp(0.65f));
                strokePaint.setColor(withAlpha(c2, 0.18f * texOp));
                for (int i = 0; i < nodes.length - 1; i++) {
                    canvas.drawLine(nodes[i][0], nodes[i][1], nodes[i + 1][0], nodes[i + 1][1], strokePaint);
                }
                fillPaint.setColor(rgba(245, 250, 255, 0.55f * texOp));
                for (float[] n : nodes) {
                    canvas.drawCircle(n[0], n[1], dp(0.9f), fillPaint);
                }
                // 3 sleek 4-point tapered Honkai starbursts
                float[][] sp = new float[][]{
                        {w * 0.74f, Math.min(dp(12f), h * 0.34f), dp(3.8f)},
                        {w * 0.89f, Math.min(dp(19f), h * 0.62f), dp(3.0f)},
                        {w * 0.60f, Math.max(dp(9f), h - dp(15f)), dp(2.7f)}
                };
                for (int i = 0; i < sp.length; i++) {
                    float sx = sp[i][0], sy = sp[i][1], sl = sp[i][2], tw = sl * 0.24f;
                    fillPaint.setColor(withAlpha(i == 1 ? c2 : c1, 0.84f));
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
                    canvas.drawPath(iconPath, fillPaint);
                    fillPaint.setColor(rgba(255, 250, 235, 0.94f));
                    canvas.drawCircle(sx, sy, dp(0.85f), fillPaint);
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
                if (mode == Mode.CARD) {
                    tmpRect.set(pLeft, pTop, w - dp(58f), pBot);
                    fillPaint.setColor(ctx.retintColor(rgba(10, 18, 41, Math.min(0.90f, 0.66f * panelOp)), lerpColor(Color.rgb(12, 16, 28), c1, 0.22f), 0.85f));
                    canvas.drawRoundRect(tmpRect, dp(4.5f), dp(4.5f), fillPaint);
                    strokePaint.setStrokeWidth(dp(0.85f));
                    strokePaint.setColor(withAlpha(c1, 0.46f));
                    canvas.drawRoundRect(tmpRect, dp(4.5f), dp(4.5f), strokePaint);
                    // Livery edge bar
                    fillPaint.setColor(ctx.retintColor(rgba(219, 59, 79, 0.92f), withAlpha(c2, 0.92f), 0.85f));
                    canvas.drawRect(tmpRect.left + dp(0.8f), tmpRect.top + dp(3.8f), tmpRect.left + dp(2.6f), tmpRect.bottom - dp(3.8f), fillPaint);
                    // Boarding-pass ticket punch notches
                    float ny = tmpRect.centerY();
                    for (float nx : new float[]{tmpRect.left, tmpRect.right}) {
                        fillPaint.setColor(ctx.retintColor(rgba(10, 15, 36, Math.min(0.92f, 0.88f * panelOp)), lerpColor(Color.rgb(10, 14, 24), c1, 0.18f), 0.85f));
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
                    tmpRect.set(dp(6f), dTop, w - dp(6f), dBot);
                    fillPaint.setColor(ctx.retintColor(rgba(12, 20, 48, Math.min(0.90f, 0.68f * panelOp)), lerpColor(Color.rgb(12, 16, 28), c2, 0.22f), 0.85f));
                    canvas.drawRoundRect(tmpRect, dp(6f), dp(6f), fillPaint);
                    strokePaint.setColor(withAlpha(c1, 0.30f));
                    canvas.drawRoundRect(tmpRect, dp(6f), dp(6f), strokePaint);
                    strokePaint.setColor(withAlpha(c2, 0.42f));
                    canvas.drawLine(tmpRect.left + dp(8f), tmpRect.top + dp(0.7f), tmpRect.right - dp(8f), tmpRect.top + dp(0.7f), strokePaint);
                }
            } else if (th.bg == AppTheme.BgStyle.DISCORD_CLIENT) {
                // Authentic darker #1E1F22 left server rail + active-server pill indicator
                fillPaint.setShader(null);
                fillPaint.setColor(rgba(30, 31, 34, Math.min(0.92f, 0.85f * panelOp)));
                canvas.drawRect(0f, 0f, dp(5.5f), h, fillPaint);
                float indH = Math.max(dp(8f), Math.min(dp(24f), h * 0.50f));
                tmpRect.set(dp(1.2f), (h - indH) * 0.5f, dp(3.8f), (h + indH) * 0.5f);
                fillPaint.setColor(rgba(242, 245, 250, 0.92f));
                canvas.drawRoundRect(tmpRect, dp(1.3f), dp(1.3f), fillPaint);
                if (mode == Mode.CARD) {
                    tmpRect.set(pLeft, pTop, w - dp(58f), pBot);
                    fillPaint.setColor(ctx.retintColor(rgba(35, 36, 40, Math.min(0.92f, 0.84f * panelOp)), lerpColor(Color.rgb(24, 26, 32), c1, 0.22f), 0.85f));
                    canvas.drawRoundRect(tmpRect, dp(5f), dp(5f), fillPaint);
                    strokePaint.setShader(null);
                    strokePaint.setStrokeWidth(dp(0.75f));
                    strokePaint.setColor(rgba(255, 255, 255, 0.08f));
                    canvas.drawRoundRect(tmpRect, dp(5f), dp(5f), strokePaint);
                    fillPaint.setColor(withAlpha(c2, 0.96f));
                    tmpRect.set(tmpRect.left + dp(0.8f), tmpRect.top + dp(2.4f), tmpRect.left + dp(3.2f), tmpRect.bottom - dp(2.4f));
                    canvas.drawRoundRect(tmpRect, dp(1.2f), dp(1.2f), fillPaint);
                    for (int i = 0; i < 3; i++) {
                        canvas.drawCircle(w - dp(69.5f) + i * dp(3.5f), pTop + dp(5.5f), dp(1.1f), fillPaint);
                    }

                    tmpRect.set(dp(6f), dTop, w - dp(6f), dBot);
                    fillPaint.setColor(ctx.retintColor(rgba(30, 31, 34, Math.min(0.92f, 0.84f * panelOp)), lerpColor(Color.rgb(20, 22, 28), c2, 0.20f), 0.85f));
                    canvas.drawRoundRect(tmpRect, dp(6f), dp(6f), fillPaint);
                    fillPaint.setColor(withAlpha(c2, 0.55f));
                    canvas.drawRect(tmpRect.left + dp(8f), tmpRect.top, tmpRect.left + dp(56f), tmpRect.top + dp(1.2f), fillPaint);
                }
            } else if (th.bg == AppTheme.BgStyle.MINECRAFT_GUI) {
                // Deepslate brick staggered texture below grass overhang (harmonized blue-slate #181B1F)
                fillPaint.setShader(null);
                strokePaint.setShader(null);
                float bw = dp(12f);
                float bh = dp(7.5f);
                int bHi = rgba(46, 54, 61, Math.min(0.90f, 0.34f * washOp));
                int bLo = rgba(26, 31, 38, Math.min(0.90f, 0.38f * washOp));
                int mortar = rgba(10, 13, 15, Math.min(0.92f, 0.44f * washOp));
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
                    strokePaint.setColor(mortar);
                    canvas.drawLine(0f, py + bh - dp(0.4f), w, py + bh - dp(0.4f), strokePaint);
                }
                // Embedded subtle pixel ore flecks bottom-right
                if (h >= dp(32f) && w >= dp(90f)) {
                    float oreA = 0.62f * lerp(0.70f, 1.0f, opNorm);
                    float ps = dp(1.8f);
                    fillPaint.setColor(rgba(66, 214, 206, oreA));
                    float ox = w - dp(19f), oy = h - dp(13f);
                    canvas.drawRect(ox, oy, ox + ps, oy + ps, fillPaint);
                    canvas.drawRect(ox + dp(2.2f), oy + dp(1.1f), ox + dp(2.2f) + ps, oy + dp(1.1f) + ps, fillPaint);
                    canvas.drawRect(ox + dp(0.8f), oy + dp(2.5f), ox + dp(0.8f) + ps, oy + dp(2.5f) + ps, fillPaint);
                    fillPaint.setColor(rgba(86, 206, 78, oreA));
                    float ex = w - dp(32f), ey = h - dp(9f);
                    canvas.drawRect(ex, ey, ex + ps, ey + ps, fillPaint);
                    canvas.drawRect(ex + dp(2.2f), ey + dp(1.4f), ex + dp(2.2f) + ps, ey + dp(1.4f) + ps, fillPaint);
                }
                // Stepped pixel-art Grass Block overhang along top edge (re-tinted when cover tint is ON)
                float grassOp = lerp(0.76f, 0.98f, opNorm);
                int gMain = ctx.retintColor(rgba(117, 185, 72, grassOp), withAlpha(c1, grassOp), 0.92f);
                int gDark = ctx.retintColor(rgba(92, 155, 54, grassOp), withAlpha(lerpColor(c1, Color.rgb(18, 22, 24), 0.25f), grassOp), 0.92f);
                int gHi = ctx.retintColor(rgba(150, 210, 95, grassOp), withAlpha(lerpColor(c1, Color.WHITE, 0.24f), grassOp), 0.92f);
                int dirt = ctx.retintColor(rgba(122, 86, 59, Math.min(0.94f, 0.86f * grassOp)), withAlpha(lerpColor(c2, Color.rgb(42, 34, 30), 0.50f), Math.min(0.94f, 0.86f * grassOp)), 0.80f);
                fillPaint.setColor(gMain);
                canvas.drawRect(0f, 0f, w, dp(3.2f), fillPaint);
                fillPaint.setColor(gHi);
                canvas.drawRect(0f, 0f, w, dp(1.1f), fillPaint);
                final float[] overhang = new float[]{1.8f, 3.6f, 1.5f, 2.8f, 4.2f, 1.8f, 3.2f, 1.1f, 3.9f, 2.2f};
                float colW = dp(4.5f);
                int gi = 0;
                for (float cxG = 0f; cxG < w; cxG += colW, gi++) {
                    float cw = Math.min(colW, w - cxG);
                    float drop = dp(overhang[gi % overhang.length]);
                    fillPaint.setColor((gi % 2 == 0) ? gMain : gDark);
                    canvas.drawRect(cxG, dp(3.2f), cxG + cw, dp(3.2f) + drop, fillPaint);
                    fillPaint.setColor(dirt);
                    canvas.drawRect(cxG, dp(3.2f) + drop, cxG + cw, dp(4.6f) + drop, fillPaint);
                }
                // Authentic 3D Minecraft panel frame
                strokePaint.setStrokeWidth(dp(1.25f));
                strokePaint.setColor(rgba(158, 173, 168, 0.32f));
                canvas.drawLine(dp(1.2f), dp(7.6f), dp(1.2f), h - dp(1.2f), strokePaint);
                strokePaint.setColor(rgba(8, 10, 13, 0.58f));
                canvas.drawLine(dp(1.2f), h - dp(1.4f), w - dp(1.2f), h - dp(1.4f), strokePaint);
                canvas.drawLine(w - dp(1.4f), dp(7.6f), w - dp(1.4f), h - dp(1.2f), strokePaint);
                strokePaint.setStrokeWidth(dp(1.1f));
                strokePaint.setColor(rgba(10, 13, 15, Math.min(0.88f, 0.76f * lerp(0.65f, 1.0f, opNorm))));
                canvas.drawRect(dp(0.55f), dp(0.55f), w - dp(0.55f), h - dp(0.55f), strokePaint);
                // Card/Settings: Recessed Deepslate nameplate & Hotbar dock
                if (mode == Mode.CARD) {
                    int dkIn = rgba(10, 13, 15, 0.84f);
                    int ltIn = rgba(107, 122, 117, 0.52f);
                    tmpRect.set(pLeft, pTop, w - dp(58f), pBot);
                    fillPaint.setColor(ctx.retintColor(rgba(18, 23, 28, Math.min(0.94f, 0.74f * panelOp)), lerpColor(Color.rgb(16, 20, 26), c1, 0.20f), 0.85f));
                    canvas.drawRect(tmpRect, fillPaint);
                    strokePaint.setStrokeWidth(dp(1.05f));
                    strokePaint.setColor(dkIn);
                    canvas.drawLine(tmpRect.left, tmpRect.top, tmpRect.right, tmpRect.top, strokePaint);
                    canvas.drawLine(tmpRect.left, tmpRect.top, tmpRect.left, tmpRect.bottom, strokePaint);
                    strokePaint.setColor(ltIn);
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

                    tmpRect.set(dp(6f), dTop, w - dp(6f), dBot);
                    fillPaint.setColor(ctx.retintColor(rgba(23, 28, 36, Math.min(0.95f, 0.80f * panelOp)), lerpColor(Color.rgb(18, 22, 28), c2, 0.20f), 0.85f));
                    canvas.drawRect(tmpRect, fillPaint);
                    strokePaint.setColor(dkIn);
                    canvas.drawLine(tmpRect.left, tmpRect.top, tmpRect.right, tmpRect.top, strokePaint);
                    canvas.drawLine(tmpRect.left, tmpRect.top, tmpRect.left, tmpRect.bottom, strokePaint);
                    strokePaint.setColor(ltIn);
                    canvas.drawLine(tmpRect.left, tmpRect.bottom, tmpRect.right, tmpRect.bottom, strokePaint);
                    canvas.drawLine(tmpRect.right, tmpRect.top, tmpRect.right, tmpRect.bottom, strokePaint);
                    // Subtle emerald accent hairline inside hotbar top
                    strokePaint.setStrokeWidth(dp(0.8f));
                    strokePaint.setColor(withAlpha(c1, 0.28f));
                    canvas.drawLine(tmpRect.left + dp(6f), tmpRect.top + dp(1.6f), tmpRect.right - dp(6f), tmpRect.top + dp(1.6f), strokePaint);
                    strokePaint.setStrokeWidth(dp(1.05f));
                    strokePaint.setColor(rgba(10, 13, 15, 0.80f));
                    canvas.drawRect(tmpRect, strokePaint);
                }
            } else if (th.bg == AppTheme.BgStyle.TACTICAL_HUD) {
                // Faint cross-grid
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.75f));
                strokePaint.setColor(rgba(166, 184, 168, 0.04f * texOp));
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
                strokePaint.setColor(withAlpha(c2, 0.14f * texOp));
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
                if (mode == Mode.CARD) {
                    tmpRect.set(pLeft, pTop, w - dp(58f), pBot);
                    fillPaint.setColor(ctx.retintColor(rgba(15, 20, 18, Math.min(0.92f, 0.72f * panelOp)), lerpColor(Color.rgb(14, 18, 18), c1, 0.20f), 0.85f));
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

                    tmpRect.set(dp(6f), dTop, w - dp(6f), dBot);
                    fillPaint.setColor(ctx.retintColor(rgba(28, 33, 30, Math.min(0.94f, 0.82f * panelOp)), lerpColor(Color.rgb(20, 24, 24), c2, 0.20f), 0.85f));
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
                drawTri(canvas, dcx, dcy - dh, dcx - dw, dcy, ml, dcy, rgba(117, 245, 107, 0.26f * texOp));
                drawTri(canvas, dcx, dcy - dh, ml, dcy, mr, dcy, rgba(61, 224, 87, 0.28f * texOp));
                drawTri(canvas, dcx, dcy - dh, mr, dcy, dcx + dw, dcy, rgba(20, 158, 56, 0.24f * texOp));
                drawTri(canvas, dcx, dcy + dh, ml, dcy, dcx - dw, dcy, rgba(46, 199, 71, 0.24f * texOp));
                drawTri(canvas, dcx, dcy + dh, mr, dcy, ml, dcy, rgba(23, 163, 56, 0.28f * texOp));
                drawTri(canvas, dcx, dcy + dh, dcx + dw, dcy, mr, dcy, rgba(13, 117, 41, 0.24f * texOp));
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.8f));
                strokePaint.setColor(rgba(255, 255, 255, 0.42f * texOp));
                canvas.drawLine(dcx, dcy - dh, ml, dcy, strokePaint);
                if (mode == Mode.CARD) {
                    tmpRect.set(pLeft, pTop, w - dp(58f), pBot);
                    fillPaint.setColor(rgba(255, 255, 255, Math.min(0.88f, 0.66f * panelOp)));
                    canvas.drawRoundRect(tmpRect, dp(8f), dp(8f), fillPaint);
                    strokePaint.setStrokeWidth(dp(0.85f));
                    strokePaint.setColor(withAlpha(c2, 0.34f));
                    canvas.drawRoundRect(tmpRect, dp(8f), dp(8f), strokePaint);
                    float bx = tmpRect.right - dp(7f), by = tmpRect.top + dp(7f);
                    int pHi = ctx.retintColor(rgba(82, 240, 92, 0.95f), withAlpha(c1, 0.95f), 0.90f);
                    int pLo = ctx.retintColor(rgba(20, 163, 51, 0.95f), withAlpha(c2, 0.95f), 0.90f);
                    drawTri(canvas, bx, by - dp(3.8f), bx - dp(2.3f), by, bx, by + dp(3.8f), pHi);
                    drawTri(canvas, bx, by - dp(3.8f), bx, by + dp(3.8f), bx + dp(2.3f), by, pLo);

                    tmpRect.set(dp(6f), dTop, w - dp(6f), dBot);
                    fillPaint.setColor(rgba(255, 255, 255, Math.min(0.90f, 0.72f * panelOp)));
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
                if (mode == Mode.CARD) {
                    // Hero Info plaque + 5 golden MLBB Rank Stars
                    tmpRect.set(pLeft, pTop, w - dp(58f), pBot);
                    fillPaint.setColor(ctx.retintColor(rgba(20, 15, 41, Math.min(0.92f, 0.78f * panelOp)), lerpColor(Color.rgb(16, 14, 28), c1, 0.22f), 0.85f));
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
                    // Upright square MLBB minimap in dedicated empty pocket below top-right Ghost/Settings buttons
                    float ms = dp(16f);
                    float mx = w - dp(28f);
                    float my = dp(31f);
                    tmpRect.set(mx, my, mx + ms, my + ms);
                    fillPaint.setColor(rgba(13, 13, 28, Math.min(0.92f, 0.76f * panelOp)));
                    canvas.drawRoundRect(tmpRect, dp(2.5f), dp(2.5f), fillPaint);
                    strokePaint.setStrokeWidth(dp(0.75f));
                    strokePaint.setColor(withAlpha(c1, 0.48f));
                    canvas.drawRoundRect(tmpRect, dp(2.5f), dp(2.5f), strokePaint);
                    float pad = dp(2.0f);
                    strokePaint.setColor(withAlpha(c1, 0.28f));
                    canvas.drawLine(mx + pad, my + ms - pad, mx + pad, my + pad, strokePaint);
                    canvas.drawLine(mx + pad, my + pad, mx + ms - pad, my + pad, strokePaint);
                    canvas.drawLine(mx + pad, my + ms - pad, mx + ms - pad, my + ms - pad, strokePaint);
                    canvas.drawLine(mx + ms - pad, my + ms - pad, mx + ms - pad, my + pad, strokePaint);
                    canvas.drawLine(mx + pad, my + ms - pad, mx + ms - pad, my + pad, strokePaint);
                    strokePaint.setStrokeWidth(dp(1.1f));
                    strokePaint.setColor(rgba(61, 184, 245, 0.32f));
                    canvas.drawLine(mx + pad, my + pad, mx + ms - pad, my + ms - pad, strokePaint);
                    float pd = dp(1.35f);
                    float lpx = mx + ms * 0.32f, lpy = my + ms * 0.32f;
                    drawTri(canvas, lpx, lpy - pd, lpx - pd, lpy, lpx, lpy + pd, rgba(156, 61, 255, 0.90f));
                    drawTri(canvas, lpx, lpy - pd, lpx, lpy + pd, lpx + pd, lpy, rgba(156, 61, 255, 0.90f));
                    float tpx = mx + ms * 0.68f, tpy = my + ms * 0.68f;
                    drawTri(canvas, tpx, tpy - pd, tpx - pd, tpy, tpx, tpy + pd, rgba(16, 194, 133, 0.90f));
                    drawTri(canvas, tpx, tpy - pd, tpx, tpy + pd, tpx + pd, tpy, rgba(16, 194, 133, 0.90f));
                    fillPaint.setColor(rgba(163, 82, 255, 0.82f));
                    canvas.drawCircle(mx + ms * 0.30f, my + ms * 0.60f, dp(0.75f), fillPaint);
                    fillPaint.setColor(rgba(255, 120, 41, 0.82f));
                    canvas.drawCircle(mx + ms * 0.60f, my + ms * 0.78f, dp(0.75f), fillPaint);
                    int blueCol = rgba(46, 168, 255, 0.90f);
                    fillPaint.setColor(blueCol);
                    canvas.drawCircle(mx + pad + dp(0.5f), my + ms - pad - dp(0.5f), dp(1.2f), fillPaint);
                    canvas.drawCircle(mx + ms * 0.15f, my + ms * 0.58f, dp(0.65f), fillPaint);
                    canvas.drawCircle(mx + ms * 0.36f, my + ms * 0.64f, dp(0.65f), fillPaint);
                    canvas.drawCircle(mx + ms * 0.44f, my + ms * 0.85f, dp(0.65f), fillPaint);
                    int redCol = rgba(255, 59, 92, 0.90f);
                    fillPaint.setColor(redCol);
                    canvas.drawCircle(mx + ms - pad - dp(0.5f), my + pad + dp(0.5f), dp(1.2f), fillPaint);
                    canvas.drawCircle(mx + ms * 0.56f, my + ms * 0.15f, dp(0.65f), fillPaint);
                    canvas.drawCircle(mx + ms * 0.64f, my + ms * 0.36f, dp(0.65f), fillPaint);
                    canvas.drawCircle(mx + ms * 0.85f, my + ms * 0.42f, dp(0.65f), fillPaint);
                    fillPaint.setColor(withAlpha(c1, 0.96f));
                    canvas.drawCircle(mx + ms - pad - dp(0.3f), my + ms - pad - dp(0.3f), dp(1.0f), fillPaint);
                    // Armored Skill Bar dock + Right-Thumb Curved Skill-Wheel watermark
                    tmpRect.set(dp(6f), dTop, w - dp(6f), dBot);
                    fillPaint.setColor(ctx.retintColor(rgba(15, 13, 36, Math.min(0.94f, 0.82f * panelOp)), lerpColor(Color.rgb(14, 14, 26), c2, 0.22f), 0.85f));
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
            } else {
                return false;
            }
        return true;
    }
}
