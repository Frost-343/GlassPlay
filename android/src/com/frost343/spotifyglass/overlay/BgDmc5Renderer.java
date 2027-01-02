package com.frost343.spotifyglass.overlay;

import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.LinearGradient;
import android.graphics.Paint;
import android.graphics.RectF;
import android.graphics.Shader;

import com.frost343.spotifyglass.AppTheme;
import com.frost343.spotifyglass.LiquidGlassOverlayView.Mode;

import static com.frost343.spotifyglass.overlay.OverlayDrawUtils.*;

/**
 * Renders Devil May Cry 5 static architectural shell backgrounds into bgCacheBitmap:
 * - YAMATO_RIFT (Vergil: tailored midnight coat pinstripes, silver-gold filigree flanks,
 *   dimensional Yamato void rift + 4 crystal shards, Katana spine, V crest + 3-tier slanted
 *   Concentration gauge, and lacquered Saya scabbard dock with mini Yamato katana)
 * - REBELLION_HELL (Dante: gothic burgundy coat stitching, DSD split-blade magma fissure,
 *   DSD crossguard top spine, riveted plaque with high-contrast SSS emblem, and Devil Arms dock
 *   with sculpted Ebony & Ivory twin pistols)
 */
final class BgDmc5Renderer {
    private final OverlayRenderContext ctx;

    BgDmc5Renderer(OverlayRenderContext ctx) {
        this.ctx = ctx;
    }

    private float dp(float v) { return ctx.dp(v); }
    private void drawTri(Canvas c, float x1, float y1, float x2, float y2, float x3, float y3, int col) {
        ctx.drawTri(c, x1, y1, x2, y2, x3, y3, col);
    }

    boolean draw(Canvas canvas, float w, float h, float corner, AppTheme th, int c1, int c2,
                 float opNorm, float washOp, float glowOp, float panelOp, float texOp) {
        final Mode mode = ctx.mode;
        final float pLeft = ctx.cardPlaqueLeftPx(th);
        final float pTop = ctx.cardPlaqueTopPx();
        final float pBot = ctx.cardPlaqueBottomPx();
        final float dTop = ctx.cardDockTopPx();
        final float dBot = ctx.cardDockBottomPx();

        if (th.bg == AppTheme.BgStyle.YAMATO_RIFT) {
            drawVergilYamato(canvas, w, h, corner, c1, c2, panelOp, texOp, mode, pLeft, pTop, pBot, dTop, dBot);
            return true;
        } else if (th.bg == AppTheme.BgStyle.REBELLION_HELL) {
            drawDanteRebellion(canvas, w, h, corner, c1, c2, panelOp, texOp, mode, pLeft, pTop, pBot, dTop, dBot);
            return true;
        }
        return false;
    }

    private void drawVergilYamato(Canvas canvas, float w, float h, float corner, int c1, int c2,
                                  float panelOp, float texOp, Mode mode,
                                  float pLeft, float pTop, float pBot, float dTop, float dBot) {
        final Paint fillPaint = ctx.fillPaint;
        final Paint strokePaint = ctx.strokePaint;
        final RectF tmpRect = ctx.tmpRect;
        final int goldTsuba = Color.rgb(235, 201, 112);

        fillPaint.setShader(null);
        strokePaint.setShader(null);

        // Tailored DMC5 coat vertical pinstripe weave
        strokePaint.setStrokeWidth(dp(0.65f));
        strokePaint.setColor(rgba(204, 230, 255, 0.036f * texOp));
        for (float sx = dp(11f); sx < w - dp(8f); sx += dp(14f)) {
            canvas.drawLine(sx, dp(4f), sx, h - dp(4f), strokePaint);
        }

        // Aristocratic silver-gold coat lapel filigree flanks
        for (int s = 0; s < 2; s++) {
            float edgeX = (s == 0) ? dp(2.8f) : (w - dp(2.8f));
            float dir = (s == 0) ? 1f : -1f;
            float apexX = edgeX + dir * dp(7.5f);
            float apexY = h * 0.48f;
            strokePaint.setStrokeWidth(dp(1.4f));
            strokePaint.setColor(withAlpha(c1, 0.24f * texOp));
            canvas.drawLine(edgeX, h * 0.14f, apexX, apexY, strokePaint);
            strokePaint.setStrokeWidth(dp(0.7f));
            strokePaint.setColor(rgba(224, 245, 255, 0.22f * texOp));
            canvas.drawLine(edgeX + dir * dp(1.6f), h * 0.20f, apexX - dir * dp(1.2f), apexY, strokePaint);
            strokePaint.setStrokeWidth(dp(1.0f));
            strokePaint.setColor(withAlpha(goldTsuba, 0.32f * texOp));
            canvas.drawLine(apexX, apexY, edgeX, h * 0.84f, strokePaint);
            float d = dp(1.7f);
            drawTri(canvas, apexX, apexY - d, apexX + d * 0.9f, apexY, apexX, apexY + d, withAlpha(goldTsuba, 0.36f * texOp));
            drawTri(canvas, apexX, apexY - d, apexX, apexY + d, apexX - d * 0.9f, apexY, withAlpha(goldTsuba, 0.36f * texOp));
        }

        // Signature Yamato Dimensional Void-Portal Rift + 4 crystalline glass shards
        float rx0 = w * 0.85f, ry0 = h * 0.03f;
        float rx1 = w * 0.36f, ry1 = h * 0.96f;
        strokePaint.setStrokeWidth(dp(5.2f));
        strokePaint.setColor(withAlpha(c1, 0.15f * texOp));
        canvas.drawLine(rx0, ry0, rx1, ry1, strokePaint);
        strokePaint.setStrokeWidth(dp(1.2f));
        strokePaint.setColor(withAlpha(c1, 0.34f * texOp));
        canvas.drawLine(rx0 - dp(1.1f), ry0, rx1 - dp(1.1f), ry1, strokePaint);
        strokePaint.setColor(withAlpha(c2, 0.32f * texOp));
        canvas.drawLine(rx0 + dp(1.1f), ry0, rx1 + dp(1.1f), ry1, strokePaint);
        strokePaint.setStrokeWidth(dp(1.8f));
        strokePaint.setColor(rgba(3, 4, 10, 0.62f * texOp));
        canvas.drawLine(rx0, ry0, rx1, ry1, strokePaint);
        strokePaint.setStrokeWidth(dp(0.65f));
        strokePaint.setColor(rgba(242, 252, 255, 0.44f * texOp));
        canvas.drawLine(rx0, ry0, rx1, ry1, strokePaint);
        // Secondary intersecting SDT violet dimensional fracture
        strokePaint.setStrokeWidth(dp(1.7f));
        strokePaint.setColor(withAlpha(c2, 0.22f * texOp));
        canvas.drawLine(w * 0.55f, h * 0.02f, w * 0.96f, h * 0.70f, strokePaint);
        strokePaint.setStrokeWidth(dp(0.55f));
        strokePaint.setColor(rgba(245, 252, 255, 0.34f * texOp));
        canvas.drawLine(w * 0.55f, h * 0.02f, w * 0.96f, h * 0.70f, strokePaint);

        // 4 floating dimensional shards
        float[][] shards = new float[][]{
                {0.75f, 0.20f, 0.80f, 0.13f, 0.78f, 0.28f, 0f},
                {0.61f, 0.65f, 0.66f, 0.56f, 0.68f, 0.70f, 1f},
                {0.46f, 0.78f, 0.50f, 0.72f, 0.49f, 0.84f, 0f},
                {0.84f, 0.44f, 0.89f, 0.39f, 0.87f, 0.50f, 1f}
        };
        strokePaint.setStrokeWidth(dp(0.55f));
        strokePaint.setColor(rgba(245, 252, 255, 0.22f * texOp));
        for (float[] sh : shards) {
            int scol = withAlpha(sh[6] > 0.5f ? c2 : c1, 0.19f * texOp);
            drawTri(canvas, w * sh[0], h * sh[1], w * sh[2], h * sh[3], w * sh[4], h * sh[5], scol);
            canvas.drawLine(w * sh[0], h * sh[1], w * sh[2], h * sh[3], strokePaint);
        }

        // Top Forged Yamato Katana Spine (Gold Tsuba Notch + Habaki -> Silver/Cyan/Violet Blade)
        float topPad = Math.max(dp(11f), corner * 0.85f);
        float topW = Math.max(dp(10f), w - topPad * 2f);
        fillPaint.setColor(withAlpha(goldTsuba, 0.92f));
        canvas.drawRect(topPad - dp(0.8f), dp(0.8f), topPad + dp(1.0f), dp(4.2f), fillPaint);
        fillPaint.setColor(withAlpha(goldTsuba, 0.88f));
        canvas.drawRect(topPad + dp(1.2f), dp(1.3f), topPad + dp(8.5f), dp(3.1f), fillPaint);
        float bladeStart = topPad + dp(9.0f);
        float bladeEnd = topPad + topW;
        if (bladeEnd > bladeStart + dp(4f)) {
            fillPaint.setShader(new LinearGradient(
                    bladeStart, 0f, bladeEnd, 0f,
                    new int[]{rgba(247, 252, 255, 0.96f), withAlpha(c1, 0.95f), rgba(230, 247, 255, 0.82f), withAlpha(c2, 0.90f), Color.TRANSPARENT},
                    new float[]{0f, 0.28f, 0.68f, 0.92f, 1f}, Shader.TileMode.CLAMP
            ));
            canvas.drawRect(bladeStart, dp(1.4f), bladeEnd, dp(2.9f), fillPaint);
            fillPaint.setShader(null);
        }

        if (mode == Mode.CARD) {
            // Poised resting Spectral Mirage Sword hovering subtly in background right
            float mx = w * 0.86f, my = h * 0.54f;
            float ma = 0.20f * texOp;
            drawTri(canvas, mx - dp(11f), my + dp(6.5f), mx + dp(11f), my - dp(8f), mx - dp(8.5f), my + dp(9f), withAlpha(c1, ma));
            strokePaint.setStrokeWidth(dp(0.7f));
            strokePaint.setColor(rgba(242, 252, 255, ma * 1.15f));
            canvas.drawLine(mx - dp(10f), my + dp(7.5f), mx + dp(10f), my - dp(7f), strokePaint);
            strokePaint.setStrokeWidth(dp(1.0f));
            strokePaint.setColor(withAlpha(goldTsuba, ma * 1.3f));
            canvas.drawLine(mx - dp(9.5f), my + dp(4.5f), mx - dp(6.8f), my + dp(9.5f), strokePaint);

            // Row 1 Lacquered Midnight Plaque + V Crest + 3-Tier Slanted Concentration Gauge (///)
            tmpRect.set(pLeft, pTop, w - dp(58f), pBot);
            fillPaint.setColor(ctx.retintColor(rgba(10, 16, 33, Math.min(0.94f, 0.80f * panelOp)), lerpColor(Color.rgb(10, 14, 28), c1, 0.22f), 0.85f));
            canvas.drawRoundRect(tmpRect, dp(5.5f), dp(5.5f), fillPaint);
            strokePaint.setStrokeWidth(dp(0.9f));
            strokePaint.setColor(withAlpha(c1, 0.54f));
            canvas.drawRoundRect(tmpRect, dp(5.5f), dp(5.5f), strokePaint);

            // Left vertical forged blade accent bar (cyan -> white -> violet)
            fillPaint.setShader(new LinearGradient(
                    tmpRect.left, tmpRect.top + dp(3f), tmpRect.left, tmpRect.bottom - dp(3f),
                    new int[]{withAlpha(c1, 0.96f), rgba(242, 252, 255, 0.92f), withAlpha(c2, 0.94f)},
                    new float[]{0f, 0.5f, 1f}, Shader.TileMode.CLAMP
            ));
            canvas.drawRoundRect(tmpRect.left + dp(1.5f), tmpRect.top + dp(4f), tmpRect.left + dp(3.2f), tmpRect.bottom - dp(4f), dp(0.9f), dp(0.9f), fillPaint);
            fillPaint.setShader(null);

            // Antique gold corner trim & upper-left katana slash glint
            strokePaint.setStrokeWidth(dp(1.05f));
            strokePaint.setColor(withAlpha(goldTsuba, 0.78f));
            canvas.drawLine(tmpRect.left + dp(3.5f), tmpRect.bottom - dp(0.8f), tmpRect.left + dp(11f), tmpRect.bottom - dp(0.8f), strokePaint);
            canvas.drawLine(tmpRect.right - dp(11f), tmpRect.bottom - dp(0.8f), tmpRect.right - dp(3.5f), tmpRect.bottom - dp(0.8f), strokePaint);
            strokePaint.setStrokeWidth(dp(1.0f));
            strokePaint.setColor(rgba(242, 252, 255, 0.85f));
            canvas.drawLine(tmpRect.left + dp(1.2f), tmpRect.top + dp(6.8f), tmpRect.left + dp(7.2f), tmpRect.top + dp(0.8f), strokePaint);

            // Sculpted Vergil "V" crest + 3-tier slanted parallelogram Concentration Gauge top-right
            float cgW = dp(28.5f);
            float cgH = dp(4.3f);
            float cgX = tmpRect.right - cgW - dp(3.5f);
            float cgY = tmpRect.top + dp(4.2f);
            // Dark housing
            fillPaint.setColor(rgba(5, 10, 23, 0.92f));
            canvas.drawRoundRect(cgX - dp(2.4f), cgY - dp(1.5f), cgX + cgW + dp(1.8f), cgY + cgH + dp(1.5f), dp(1.8f), dp(1.8f), fillPaint);
            strokePaint.setStrokeWidth(dp(0.7f));
            strokePaint.setColor(rgba(214, 240, 255, 0.38f));
            canvas.drawRoundRect(cgX - dp(2.4f), cgY - dp(1.5f), cgX + cgW + dp(1.8f), cgY + cgH + dp(1.5f), dp(1.8f), dp(1.8f), strokePaint);

            // "V" emblem + gold diamond pip beside gauge
            float vcx = cgX - dp(6.8f);
            float vcy = cgY + cgH * 0.5f;
            strokePaint.setStrokeWidth(dp(1.15f));
            strokePaint.setColor(withAlpha(c1, 0.96f));
            canvas.drawLine(vcx - dp(2.2f), vcy - dp(2.0f), vcx, vcy + dp(2.2f), strokePaint);
            strokePaint.setColor(withAlpha(c2, 0.96f));
            canvas.drawLine(vcx, vcy + dp(2.2f), vcx + dp(2.2f), vcy - dp(2.0f), strokePaint);
            float vd = dp(1.15f);
            drawTri(canvas, vcx, vcy - dp(3.1f), vcx + vd, vcy - dp(2.0f), vcx, vcy - dp(0.9f), withAlpha(goldTsuba, 0.90f));
            drawTri(canvas, vcx, vcy - dp(3.1f), vcx, vcy - dp(0.9f), vcx - vd, vcy - dp(2.0f), withAlpha(goldTsuba, 0.90f));

            // 3 forward-slanted parallelogram cells (///) filled to Tier 2.6
            float skew = dp(1.7f);
            float cellW = dp(7.4f);
            float cellStep = dp(8.8f);
            float[] tierFills = new float[]{1.0f, 1.0f, 0.65f};
            for (int ti = 0; ti < 3; ti++) {
                float sx = cgX + ti * cellStep;
                int bgCell = rgba(20, 36, 69, 0.90f);
                drawTri(canvas, sx + skew, cgY, sx + cellW + skew, cgY, sx, cgY + cgH, bgCell);
                drawTri(canvas, sx + cellW + skew, cgY, sx + cellW, cgY + cgH, sx, cgY + cgH, bgCell);
                float fw = cellW * tierFills[ti];
                int fc = (ti == 2) ? withAlpha(c2, 0.98f)
                        : (ti == 1 ? withAlpha(lerpColor(c1, Color.rgb(235, 250, 255), 0.30f), 0.98f) : withAlpha(c1, 0.98f));
                drawTri(canvas, sx + skew, cgY, sx + fw + skew, cgY, sx, cgY + cgH, fc);
                drawTri(canvas, sx + fw + skew, cgY, sx + fw, cgY + cgH, sx, cgY + cgH, fc);
                strokePaint.setStrokeWidth(dp(0.6f));
                strokePaint.setColor(rgba(247, 252, 255, 0.78f));
                canvas.drawLine(sx + skew + dp(0.5f), cgY + dp(0.65f), sx + fw + skew - dp(0.4f), cgY + dp(0.65f), strokePaint);
            }

            // Row 3 Forged Yamato Lacquered Saya (Scabbard) Dock
            tmpRect.set(dp(6f), dTop, w - dp(6f), dBot);
            fillPaint.setShader(new LinearGradient(
                    tmpRect.left, tmpRect.top, tmpRect.left, tmpRect.bottom,
                    ctx.retintColor(rgba(13, 20, 41, Math.min(0.96f, 0.86f * panelOp)), lerpColor(Color.rgb(12, 16, 32), c1, 0.22f), 0.85f),
                    ctx.retintColor(rgba(6, 10, 23, Math.min(0.97f, 0.90f * panelOp)), lerpColor(Color.rgb(8, 10, 20), c2, 0.18f), 0.85f),
                    Shader.TileMode.CLAMP
            ));
            canvas.drawRoundRect(tmpRect, dp(5.5f), dp(5.5f), fillPaint);
            fillPaint.setShader(null);

            // Subtle inlaid diagonal diamond tsuka-ito weave across dock body
            strokePaint.setStrokeWidth(dp(0.7f));
            strokePaint.setColor(withAlpha(c1, 0.08f));
            float cyD = tmpRect.centerY();
            for (float dxW = tmpRect.left + dp(12f); dxW < tmpRect.right - dp(12f); dxW += dp(13f)) {
                canvas.drawLine(dxW - dp(4.8f), cyD, dxW, cyD - dp(4.8f), strokePaint);
                canvas.drawLine(dxW, cyD - dp(4.8f), dxW + dp(4.8f), cyD, strokePaint);
                canvas.drawLine(dxW - dp(4.8f), cyD, dxW, cyD + dp(4.8f), strokePaint);
                canvas.drawLine(dxW, cyD + dp(4.8f), dxW + dp(4.8f), cyD, strokePaint);
            }
            strokePaint.setStrokeWidth(dp(0.9f));
            strokePaint.setColor(withAlpha(c1, 0.56f));
            canvas.drawRoundRect(tmpRect, dp(5.5f), dp(5.5f), strokePaint);

            // Gold Kojiri / Koiguchi scabbard end-cap collars on flanks
            strokePaint.setStrokeWidth(dp(1.25f));
            strokePaint.setColor(withAlpha(goldTsuba, 0.78f));
            canvas.drawLine(tmpRect.left + dp(4.5f), tmpRect.top + dp(4.8f), tmpRect.left + dp(4.5f), tmpRect.bottom - dp(4.8f), strokePaint);
            canvas.drawLine(tmpRect.right - dp(4.5f), tmpRect.top + dp(4.8f), tmpRect.right - dp(4.5f), tmpRect.bottom - dp(4.8f), strokePaint);
            // Luminous forged katana top seam
            strokePaint.setStrokeWidth(dp(1.2f));
            strokePaint.setShader(new LinearGradient(
                    tmpRect.left + dp(7f), tmpRect.top, tmpRect.right - dp(7f), tmpRect.top,
                    new int[]{withAlpha(c1, 0.94f), rgba(242, 252, 255, 0.92f), withAlpha(c2, 0.94f)},
                    new float[]{0f, 0.52f, 1f}, Shader.TileMode.CLAMP
            ));
            canvas.drawLine(tmpRect.left + dp(7f), tmpRect.top + dp(0.75f), tmpRect.right - dp(7f), tmpRect.top + dp(0.75f), strokePaint);
            strokePaint.setShader(null);

            // Sculpted miniature Yamato Katana resting along dock bottom-right
            float wy = tmpRect.bottom - dp(3.5f);
            float tsubaX = tmpRect.right - dp(36f);
            float tipX = Math.max(tmpRect.left + dp(12f), tsubaX - dp(36f));
            drawTri(canvas, tipX - dp(4.5f), wy - dp(0.45f), tipX + dp(1.5f), wy - dp(1.0f), tipX + dp(1.5f), wy + dp(0.95f), rgba(245, 252, 255, 0.92f));
            strokePaint.setStrokeWidth(dp(1.65f));
            strokePaint.setColor(withAlpha(c1, 0.78f));
            canvas.drawLine(tipX + dp(1.2f), wy + dp(0.35f), tsubaX - dp(2.0f), wy + dp(0.35f), strokePaint);
            strokePaint.setStrokeWidth(dp(0.85f));
            strokePaint.setColor(rgba(247, 252, 255, 0.92f));
            canvas.drawLine(tipX + dp(0.8f), wy - dp(0.3f), tsubaX - dp(2.0f), wy - dp(0.3f), strokePaint);
            // Gold habaki + tall tsuba guard
            fillPaint.setColor(withAlpha(goldTsuba, 0.92f));
            canvas.drawRect(tsubaX - dp(2.5f), wy - dp(1.0f), tsubaX, wy + dp(1.0f), fillPaint);
            strokePaint.setStrokeWidth(dp(1.6f));
            strokePaint.setColor(withAlpha(goldTsuba, 0.94f));
            canvas.drawLine(tsubaX + dp(0.5f), wy - dp(2.8f), tsubaX + dp(0.5f), wy + dp(2.8f), strokePaint);
            // 5 tsuka-ito diamond wraps + gold kashira pommel
            float wx = tsubaX + dp(4.2f);
            for (int wi = 0; wi < 5; wi++) {
                float dd = dp(1.7f);
                int wcol = (wi == 4) ? withAlpha(c2, 0.96f) : withAlpha(c1, 0.86f);
                drawTri(canvas, wx, wy - dd * 0.72f, wx + dd, wy, wx, wy + dd * 0.72f, wcol);
                drawTri(canvas, wx, wy - dd * 0.72f, wx, wy + dd * 0.72f, wx - dd, wy, wcol);
                wx += dp(5.2f);
            }
            fillPaint.setColor(withAlpha(goldTsuba, 0.92f));
            canvas.drawRect(wx - dp(1.8f), wy - dp(1.1f), wx + dp(0.5f), wy + dp(1.1f), fillPaint);
        }
    }

    private void drawDanteRebellion(Canvas canvas, float w, float h, float corner, int c1, int c2,
                                    float panelOp, float texOp, Mode mode,
                                    float pLeft, float pTop, float pBot, float dTop, float dBot) {
        final Paint fillPaint = ctx.fillPaint;
        final Paint strokePaint = ctx.strokePaint;
        final RectF tmpRect = ctx.tmpRect;
        final int gunmetal = Color.rgb(198, 204, 214);
        final int ivory = Color.rgb(245, 240, 227);

        fillPaint.setShader(null);
        strokePaint.setShader(null);

        // Gothic burgundy leather coat stitched lapel seams + gunmetal pin studs
        strokePaint.setStrokeWidth(dp(0.85f));
        strokePaint.setColor(rgba(235, 220, 224, 0.068f * texOp));
        canvas.drawLine(dp(8f), dp(20f), dp(27f), h - dp(14f), strokePaint);
        canvas.drawLine(w - dp(8f), dp(20f), w - dp(27f), h - dp(14f), strokePaint);
        strokePaint.setStrokeWidth(dp(0.6f));
        strokePaint.setColor(withAlpha(c1, 0.14f * texOp));
        canvas.drawLine(dp(10.5f), dp(22f), dp(29.5f), h - dp(12.5f), strokePaint);
        canvas.drawLine(w - dp(10.5f), dp(22f), w - dp(29.5f), h - dp(12.5f), strokePaint);
        fillPaint.setColor(withAlpha(gunmetal, 0.28f * texOp));
        canvas.drawCircle(dp(11f), h * 0.52f, dp(1.1f), fillPaint);
        canvas.drawCircle(w - dp(11f), h * 0.52f, dp(1.1f), fillPaint);

        // Resting Devil Sword Dante (DSD) Split-Blade Magma Fissure on right-mid flank
        float rkx = w * 0.80f, rky = h * 0.44f;
        drawTri(canvas, rkx - dp(12f), rky + dp(18f), rkx + dp(3f), rky - dp(17f), rkx + dp(9.5f), rky - dp(1.5f), rgba(8, 3, 4, 0.52f * texOp));
        strokePaint.setStrokeWidth(dp(1.35f));
        strokePaint.setColor(withAlpha(c1, 0.24f * texOp));
        canvas.drawLine(rkx - dp(12f), rky + dp(18f), rkx + dp(3f), rky - dp(17f), strokePaint);
        strokePaint.setStrokeWidth(dp(1.1f));
        strokePaint.setColor(withAlpha(c2, 0.24f * texOp));
        canvas.drawLine(rkx + dp(3f), rky - dp(17f), rkx + dp(9.5f), rky - dp(1.5f), strokePaint);

        // Secondary obsidian magma veins in lower corners
        strokePaint.setStrokeWidth(dp(1.0f));
        strokePaint.setColor(withAlpha(c2, 0.16f * texOp));
        canvas.drawLine(dp(5.5f), h * 0.86f, dp(19f), h * 0.75f, strokePaint);
        canvas.drawLine(dp(19f), h * 0.75f, dp(31f), h * 0.87f, strokePaint);
        canvas.drawLine(w - dp(5.5f), h * 0.79f, w - dp(21f), h * 0.66f, strokePaint);
        canvas.drawLine(w - dp(21f), h * 0.66f, w - dp(33f), h * 0.73f, strokePaint);

        // Top Spine: DSD Metallic Ridge + Twin-Horned Crossguard Diamond
        float topPad = Math.max(dp(12f), corner * 0.85f);
        float topW = Math.max(dp(10f), w - topPad * 2f);
        fillPaint.setShader(new LinearGradient(
                topPad, 0f, topPad + topW, 0f,
                new int[]{Color.TRANSPARENT, withAlpha(c1, 0.92f), withAlpha(c2, 0.96f), withAlpha(c1, 0.92f), Color.TRANSPARENT},
                new float[]{0f, 0.20f, 0.50f, 0.80f, 1f}, Shader.TileMode.CLAMP
        ));
        canvas.drawRect(topPad, dp(1.4f), topPad + topW, dp(3.0f), fillPaint);
        fillPaint.setShader(null);
        float midX = w * 0.5f;
        strokePaint.setStrokeWidth(dp(1.05f));
        strokePaint.setColor(withAlpha(gunmetal, 0.88f));
        canvas.drawLine(midX - dp(19f), dp(2.2f), midX - dp(6f), dp(2.2f), strokePaint);
        canvas.drawLine(midX + dp(6f), dp(2.2f), midX + dp(19f), dp(2.2f), strokePaint);
        drawTri(canvas, midX - dp(8f), dp(2.1f), midX - dp(3.2f), dp(0.8f), midX - dp(2.8f), dp(4.2f), withAlpha(gunmetal, 0.90f));
        drawTri(canvas, midX + dp(8f), dp(2.1f), midX + dp(3.2f), dp(0.8f), midX + dp(2.8f), dp(4.2f), withAlpha(gunmetal, 0.90f));
        int jewelCol = withAlpha(lerpColor(c1, c2, 0.48f), 0.98f);
        drawTri(canvas, midX, dp(0.7f), midX + dp(3.3f), dp(2.9f), midX, dp(5.1f), jewelCol);
        drawTri(canvas, midX, dp(0.7f), midX, dp(5.1f), midX - dp(3.3f), dp(2.9f), jewelCol);
        fillPaint.setColor(ivory);
        canvas.drawCircle(midX, dp(2.9f), dp(0.95f), fillPaint);

        if (mode == Mode.CARD) {
            // Row 1 Riveted Metallic-Bevel Plaque + High-Contrast "SSS" Style Emblem
            tmpRect.set(pLeft, pTop, w - dp(58f), pBot);
            fillPaint.setColor(ctx.retintColor(rgba(28, 9, 12, Math.min(0.95f, 0.84f * panelOp)), lerpColor(Color.rgb(20, 8, 11), c1, 0.22f), 0.85f));
            canvas.drawRoundRect(tmpRect, dp(5.5f), dp(5.5f), fillPaint);
            strokePaint.setStrokeWidth(dp(0.95f));
            strokePaint.setColor(withAlpha(c1, 0.56f));
            canvas.drawRoundRect(tmpRect, dp(5.5f), dp(5.5f), strokePaint);
            // Left vertical crimson->molten accent bar
            fillPaint.setShader(new LinearGradient(
                    tmpRect.left, tmpRect.top + dp(3f), tmpRect.left, tmpRect.bottom - dp(3f),
                    withAlpha(c1, 0.98f), withAlpha(c2, 0.96f), Shader.TileMode.CLAMP
            ));
            canvas.drawRoundRect(tmpRect.left + dp(1.5f), tmpRect.top + dp(4f), tmpRect.left + dp(3.2f), tmpRect.bottom - dp(4f), dp(0.9f), dp(0.9f), fillPaint);
            fillPaint.setShader(null);
            // Brushed gunmetal rivet studs on left corners
            fillPaint.setColor(withAlpha(gunmetal, 0.72f));
            canvas.drawCircle(tmpRect.left + dp(5.2f), tmpRect.top + dp(4.5f), dp(0.8f), fillPaint);
            canvas.drawCircle(tmpRect.left + dp(5.2f), tmpRect.bottom - dp(4.5f), dp(0.8f), fillPaint);

            // High-Contrast DMC 5 "SSS" Smokin' Sexy Style Badge top-right of plaque
            float bw = dp(28.5f);
            float bh = dp(13.2f);
            float bx = tmpRect.right - bw - dp(3.2f);
            float by = tmpRect.top + dp(3.2f);
            // Dark obsidian housing with crimson->gold charge backdrop + 3-tier bottom bar
            fillPaint.setColor(rgba(16, 4, 6, 0.94f));
            canvas.drawRoundRect(bx, by, bx + bw, by + bh, dp(2.6f), dp(2.6f), fillPaint);
            fillPaint.setShader(new LinearGradient(
                    bx, by, bx + bw, by,
                    new int[]{withAlpha(c1, 0.36f), withAlpha(c2, 0.42f)},
                    null, Shader.TileMode.CLAMP
            ));
            canvas.drawRoundRect(bx + dp(0.8f), by + dp(0.8f), bx + bw - dp(0.8f), by + bh - dp(2.8f), dp(2.0f), dp(2.0f), fillPaint);
            fillPaint.setShader(null);
            // Bottom 3-tier charge bar
            float barY = by + bh - dp(2.5f);
            fillPaint.setColor(withAlpha(c2, 0.96f));
            canvas.drawRoundRect(bx + dp(1.8f), barY, bx + bw - dp(1.8f), barY + dp(1.6f), dp(0.8f), dp(0.8f), fillPaint);
            strokePaint.setStrokeWidth(dp(0.85f));
            strokePaint.setColor(rgba(8, 3, 4, 0.95f));
            float barW = bw - dp(3.6f);
            canvas.drawLine(bx + dp(1.8f) + barW * 0.333f, barY, bx + dp(1.8f) + barW * 0.333f, barY + dp(1.6f), strokePaint);
            canvas.drawLine(bx + dp(1.8f) + barW * 0.666f, barY, bx + dp(1.8f) + barW * 0.666f, barY + dp(1.6f), strokePaint);
            // Badge border + silver corner bevel ticks
            strokePaint.setStrokeWidth(dp(0.95f));
            strokePaint.setColor(withAlpha(c2, 0.88f));
            canvas.drawRoundRect(bx, by, bx + bw, by + bh, dp(2.6f), dp(2.6f), strokePaint);
            strokePaint.setStrokeWidth(dp(0.7f));
            strokePaint.setColor(withAlpha(gunmetal, 0.72f));
            canvas.drawLine(bx + dp(0.8f), by + dp(2.6f), bx + dp(2.6f), by + dp(0.8f), strokePaint);
            canvas.drawLine(bx + bw - dp(2.6f), by + dp(0.8f), bx + bw - dp(0.8f), by + dp(2.6f), strokePaint);

            // Three bold vector "S" glyphs (crimson -> magma -> molten cream-gold)
            float sy = by + dp(2.2f);
            float sh = dp(6.8f);
            float sw = dp(5.2f);
            strokePaint.setStrokeCap(Paint.Cap.ROUND);
            int[] sCols = new int[]{
                    withAlpha(lerpColor(c1, Color.rgb(255, 190, 120), 0.32f), 0.98f),
                    withAlpha(lerpColor(c2, Color.rgb(255, 224, 140), 0.35f), 0.99f),
                    rgba(255, 247, 214, 0.99f)
            };
            for (int si = 0; si < 3; si++) {
                float lx = bx + dp(3.4f) + si * dp(8.1f);
                // Soft glow pass
                strokePaint.setStrokeWidth(dp(2.0f));
                strokePaint.setColor(withAlpha(si == 0 ? c1 : c2, 0.38f));
                drawSGlyph(canvas, lx, sy, sw, sh, strokePaint);
                // Crisp foreground stroke
                strokePaint.setStrokeWidth(dp(1.25f));
                strokePaint.setColor(sCols[si]);
                drawSGlyph(canvas, lx, sy, sw, sh, strokePaint);
            }

            // Row 3 Devil Arms Forge Dock + Sculpted Ebony & Ivory Pistols
            tmpRect.set(dp(6f), dTop, w - dp(6f), dBot);
            fillPaint.setShader(new LinearGradient(
                    tmpRect.left, tmpRect.top, tmpRect.left, tmpRect.bottom,
                    ctx.retintColor(rgba(28, 11, 14, Math.min(0.96f, 0.86f * panelOp)), lerpColor(Color.rgb(24, 9, 12), c1, 0.22f), 0.85f),
                    ctx.retintColor(rgba(13, 5, 7, Math.min(0.97f, 0.90f * panelOp)), lerpColor(Color.rgb(12, 5, 7), c2, 0.16f), 0.85f),
                    Shader.TileMode.CLAMP
            ));
            canvas.drawRoundRect(tmpRect, dp(6f), dp(6f), fillPaint);
            fillPaint.setShader(null);
            // Crosshatch leather grip lines
            strokePaint.setStrokeWidth(dp(0.65f));
            strokePaint.setColor(withAlpha(c1, 0.08f));
            for (float hx = tmpRect.left + dp(12f); hx < tmpRect.right - dp(12f); hx += dp(13f)) {
                canvas.drawLine(hx - dp(3.2f), tmpRect.top + dp(6f), hx + dp(3.2f), tmpRect.bottom - dp(6f), strokePaint);
            }
            strokePaint.setStrokeWidth(dp(0.9f));
            strokePaint.setColor(withAlpha(c1, 0.56f));
            canvas.drawRoundRect(tmpRect, dp(6f), dp(6f), strokePaint);
            // Gunmetal corner rivets
            fillPaint.setColor(withAlpha(gunmetal, 0.68f));
            canvas.drawCircle(tmpRect.left + dp(3.8f), tmpRect.top + dp(5f), dp(0.85f), fillPaint);
            canvas.drawCircle(tmpRect.left + dp(3.8f), tmpRect.bottom - dp(5f), dp(0.85f), fillPaint);
            canvas.drawCircle(tmpRect.right - dp(3.8f), tmpRect.top + dp(5f), dp(0.85f), fillPaint);
            canvas.drawCircle(tmpRect.right - dp(3.8f), tmpRect.bottom - dp(5f), dp(0.85f), fillPaint);
            // Crimson -> Molten Gold -> Crimson top trim
            strokePaint.setStrokeWidth(dp(1.2f));
            strokePaint.setShader(new LinearGradient(
                    tmpRect.left + dp(7f), tmpRect.top, tmpRect.right - dp(7f), tmpRect.top,
                    new int[]{withAlpha(c1, 0.94f), withAlpha(c2, 0.96f), withAlpha(c1, 0.94f)},
                    new float[]{0f, 0.5f, 1f}, Shader.TileMode.CLAMP
            ));
            canvas.drawLine(tmpRect.left + dp(7f), tmpRect.top + dp(0.75f), tmpRect.right - dp(7f), tmpRect.top + dp(0.75f), strokePaint);
            strokePaint.setShader(null);

            // Sculpted Ebony & Ivory Twin Pistols tucked in dock bottom-right
            float py = tmpRect.bottom - dp(5.5f);
            // Ebony (dark matte gunmetal slide, silver line, ivory grip)
            float ex = tmpRect.right - dp(27f);
            fillPaint.setColor(rgba(46, 48, 59, 0.98f));
            canvas.drawRoundRect(ex, py, ex + dp(9.0f), py + dp(2.2f), dp(0.8f), dp(0.8f), fillPaint);
            strokePaint.setStrokeWidth(dp(0.55f));
            strokePaint.setColor(withAlpha(gunmetal, 0.72f));
            canvas.drawLine(ex + dp(1.2f), py + dp(0.85f), ex + dp(7.4f), py + dp(0.85f), strokePaint);
            fillPaint.setColor(withAlpha(ivory, 0.92f));
            canvas.drawRoundRect(ex + dp(0.3f), py + dp(1.9f), ex + dp(2.9f), py + dp(4.1f), dp(0.55f), dp(0.55f), fillPaint);
            strokePaint.setColor(withAlpha(c1, 0.72f));
            canvas.drawRoundRect(ex, py, ex + dp(9.0f), py + dp(2.2f), dp(0.8f), dp(0.8f), strokePaint);
            // Ivory (brushed ivory-silver slide, dark grip)
            float ix = tmpRect.right - dp(15.5f);
            fillPaint.setColor(withAlpha(ivory, 0.97f));
            canvas.drawRoundRect(ix, py, ix + dp(9.0f), py + dp(2.2f), dp(0.8f), dp(0.8f), fillPaint);
            fillPaint.setColor(rgba(41, 41, 51, 0.96f));
            canvas.drawRoundRect(ix + dp(6.1f), py + dp(1.9f), ix + dp(8.7f), py + dp(4.1f), dp(0.55f), dp(0.55f), fillPaint);
            strokePaint.setColor(rgba(82, 87, 97, 0.55f));
            canvas.drawLine(ix + dp(1.1f), py + dp(0.85f), ix + dp(6.9f), py + dp(0.85f), strokePaint);
        }
    }

    private void drawSGlyph(Canvas c, float lx, float sy, float sw, float sh, Paint p) {
        float midY = sy + sh * 0.5f;
        c.drawLine(lx + sw, sy, lx, sy, p);
        c.drawLine(lx, sy, lx, midY, p);
        c.drawLine(lx, midY, lx + sw, midY, p);
        c.drawLine(lx + sw, midY, lx + sw, sy + sh, p);
        c.drawLine(lx + sw, sy + sh, lx, sy + sh, p);
    }
}
