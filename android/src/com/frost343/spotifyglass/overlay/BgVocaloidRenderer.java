package com.frost343.spotifyglass.overlay;

import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.LinearGradient;
import android.graphics.Paint;
import android.graphics.RectF;
import android.graphics.Shader;
import android.graphics.Typeface;
import android.text.TextPaint;

import com.frost343.spotifyglass.AppTheme;
import com.frost343.spotifyglass.LiquidGlassOverlayView.Mode;

import static com.frost343.spotifyglass.overlay.OverlayDrawUtils.*;

/**
 * Renders Vocaloid & SynthV static architectural shell backgrounds into bgCacheBitmap:
 * - VOCALOID_STAGE (Hatsune Miku: concert spotlights, piano-roll grid, "01" LED & mini leek)
 * - CHIMERA_STAGE (Kasane Teto: Parisian burgundy velvet coat, brass stitching, "0401" badge & mini baguette)
 * - NERU_PHONE (Akita Neru: 2007 Keitai chassis, signal/battery status bar, backlit LCD & mini flip phone)
 */
final class BgVocaloidRenderer {
    private final OverlayRenderContext ctx;

    BgVocaloidRenderer(OverlayRenderContext ctx) {
        this.ctx = ctx;
    }

    private float dp(float v) { return ctx.dp(v); }
    private Typeface tfBold(AppTheme th) { return ctx.tfBold(th); }

    boolean draw(Canvas canvas, float w, float h, float corner, AppTheme th, int c1, int c2,
                 float opNorm, float washOp, float glowOp, float panelOp, float texOp) {
        final Paint fillPaint = ctx.fillPaint;
        final Paint strokePaint = ctx.strokePaint;
        final TextPaint textPaint = ctx.textPaint;
        final RectF tmpRect = ctx.tmpRect;
        final Mode mode = ctx.mode;
        final float pLeft = ctx.cardPlaqueLeftPx(th);
        final float pTop = ctx.cardPlaqueTopPx();
        final float pBot = ctx.cardPlaqueBottomPx();
        final float dTop = ctx.cardDockTopPx();
        final float dBot = ctx.cardDockBottomPx();

        if (th.bg == AppTheme.BgStyle.VOCALOID_STAGE) {
            drawMikuStage(canvas, w, h, corner, th, c1, c2, panelOp, texOp, mode, pLeft, pTop, pBot, dTop, dBot);
            return true;
        } else if (th.bg == AppTheme.BgStyle.CHIMERA_STAGE) {
            drawTetoChimera(canvas, w, h, corner, th, c1, c2, panelOp, texOp, mode, pLeft, pTop, pBot, dTop, dBot);
            return true;
        } else if (th.bg == AppTheme.BgStyle.NERU_PHONE) {
            drawNeruPhone(canvas, w, h, corner, th, c1, c2, panelOp, texOp, mode, pLeft, pTop, pBot, dTop, dBot);
            return true;
        }
        return false;
    }

    private void drawMikuStage(Canvas canvas, float w, float h, float corner, AppTheme th, int c1, int c2,
                               float panelOp, float texOp, Mode mode,
                               float pLeft, float pTop, float pBot, float dTop, float dBot) {
        final Paint fillPaint = ctx.fillPaint;
        final Paint strokePaint = ctx.strokePaint;
        final TextPaint textPaint = ctx.textPaint;
        final RectF tmpRect = ctx.tmpRect;

        fillPaint.setShader(null);
        strokePaint.setShader(null);
        // Subtle diagonal concert spotlight beams
        strokePaint.setStrokeWidth(dp(16f));
        strokePaint.setColor(withAlpha(c1, 0.065f * texOp));
        canvas.drawLine(w * 0.14f, -dp(4f), w * 0.42f, h + dp(4f), strokePaint);
        strokePaint.setStrokeWidth(dp(12f));
        strokePaint.setColor(withAlpha(c2, 0.055f * texOp));
        canvas.drawLine(w * 0.82f, -dp(4f), w * 0.56f, h + dp(4f), strokePaint);

        // Piano-roll micro-grid backdrop
        strokePaint.setStrokeWidth(dp(0.55f));
        strokePaint.setColor(withAlpha(c1, 0.055f * texOp));
        float gxStep = dp(16f);
        float gyStep = dp(10f);
        for (float gx = gxStep; gx < w; gx += gxStep) {
            canvas.drawLine(gx, dp(4f), gx, h - dp(4f), strokePaint);
        }
        for (float gy = gyStep; gy < h; gy += gyStep) {
            canvas.drawLine(dp(4f), gy, w - dp(4f), gy, strokePaint);
        }

        // Top teal -> magenta neon concert header bar
        float barIns = Math.max(dp(12f), corner * 0.8f);
        if (w > barIns * 2f + dp(6f)) {
            fillPaint.setShader(new LinearGradient(
                    barIns, 0f, w - barIns, 0f,
                    withAlpha(c1, 0.92f), withAlpha(c2, 0.92f), Shader.TileMode.CLAMP
            ));
            tmpRect.set(barIns, dp(1.1f), w - barIns, dp(2.7f));
            canvas.drawRoundRect(tmpRect, dp(0.8f), dp(0.8f), fillPaint);
            fillPaint.setShader(null);
        }

        if (mode == Mode.CARD) {
            // Row 1 Vocaloid Display Plaque + glowing "01" LED badge + mini Leek (Puerro)
            tmpRect.set(pLeft, pTop, w - dp(58f), pBot);
            fillPaint.setColor(ctx.retintColor(rgba(10, 16, 26, Math.min(0.90f, 0.68f * panelOp)), lerpColor(Color.rgb(10, 14, 24), c1, 0.22f), 0.85f));
            canvas.drawRoundRect(tmpRect, dp(8f), dp(8f), fillPaint);
            strokePaint.setStrokeWidth(dp(0.85f));
            strokePaint.setColor(withAlpha(c1, 0.44f));
            canvas.drawRoundRect(tmpRect, dp(8f), dp(8f), strokePaint);
            // Left teal-to-magenta vertical concert accent bar
            fillPaint.setShader(new LinearGradient(
                    tmpRect.left, tmpRect.top + dp(4f), tmpRect.left, tmpRect.bottom - dp(4f),
                    withAlpha(c1, 0.96f), withAlpha(c2, 0.92f), Shader.TileMode.CLAMP
            ));
            canvas.drawRoundRect(tmpRect.left + dp(1.0f), tmpRect.top + dp(4f), tmpRect.left + dp(2.6f), tmpRect.bottom - dp(4f), dp(0.8f), dp(0.8f), fillPaint);
            fillPaint.setShader(null);

            // Glowing "01" LED badge top-right of Row 1 plaque
            textPaint.setTypeface(tfBold(th));
            textPaint.setTextSize(dp(7.6f));
            textPaint.setTextAlign(Paint.Align.RIGHT);
            textPaint.setColor(withAlpha(c2, 0.94f));
            float bRight = tmpRect.right - dp(4.5f);
            float bBase = tmpRect.top + dp(9.5f);
            canvas.drawText("01", bRight, bBase, textPaint);
            strokePaint.setStrokeWidth(dp(0.8f));
            strokePaint.setColor(withAlpha(c1, 0.72f));
            canvas.drawLine(bRight - dp(10f), bBase + dp(2.0f), bRight, bBase + dp(2.0f), strokePaint);

            // Signature miniature Hatsune Miku Leek (Negi / Puerro) in bottom-right of plaque
            float lx = tmpRect.right - dp(10.5f);
            float ly = tmpRect.bottom - dp(6.8f);
            int sc = canvas.save();
            canvas.rotate(-34f, lx, ly);
            strokePaint.setStrokeCap(Paint.Cap.ROUND);
            // Dark outline silhouette
            strokePaint.setStrokeWidth(dp(3.0f));
            strokePaint.setColor(rgba(8, 22, 16, 0.86f));
            canvas.drawLine(lx - dp(5.2f), ly, lx + dp(1.8f), ly, strokePaint);
            // Root wisps at white bulb tip
            strokePaint.setStrokeWidth(dp(0.6f));
            strokePaint.setColor(rgba(220, 236, 214, 0.80f));
            canvas.drawLine(lx - dp(5.4f), ly - dp(0.4f), lx - dp(6.6f), ly - dp(1.1f), strokePaint);
            canvas.drawLine(lx - dp(5.4f), ly + dp(0.4f), lx - dp(6.6f), ly + dp(1.0f), strokePaint);
            // White lower bulb/stalk
            strokePaint.setStrokeWidth(dp(2.0f));
            strokePaint.setColor(rgba(244, 252, 246, 0.98f));
            canvas.drawLine(lx - dp(5.0f), ly, lx - dp(0.8f), ly, strokePaint);
            // Pale-green midsection
            strokePaint.setStrokeWidth(dp(2.0f));
            strokePaint.setColor(rgba(158, 235, 118, 0.98f));
            canvas.drawLine(lx - dp(1.1f), ly, lx + dp(1.9f), ly, strokePaint);
            // Twin forked vibrant emerald-green leek leaves
            strokePaint.setStrokeWidth(dp(1.35f));
            strokePaint.setColor(rgba(48, 206, 108, 0.98f));
            canvas.drawLine(lx + dp(1.5f), ly - dp(0.2f), lx + dp(5.6f), ly - dp(2.0f), strokePaint);
            strokePaint.setColor(rgba(36, 182, 92, 0.98f));
            canvas.drawLine(lx + dp(1.5f), ly + dp(0.3f), lx + dp(5.4f), ly + dp(1.8f), strokePaint);
            canvas.restoreToCount(sc);

            // Row 3 Synth Console Dock + piano-roll mini key ticks along bottom edge
            tmpRect.set(dp(6f), dTop, w - dp(6f), dBot);
            fillPaint.setColor(ctx.retintColor(rgba(10, 16, 26, Math.min(0.92f, 0.72f * panelOp)), lerpColor(Color.rgb(10, 14, 24), c2, 0.20f), 0.85f));
            canvas.drawRoundRect(tmpRect, dp(10f), dp(10f), fillPaint);
            strokePaint.setStrokeWidth(dp(0.85f));
            strokePaint.setColor(withAlpha(c1, 0.42f));
            canvas.drawRoundRect(tmpRect, dp(10f), dp(10f), strokePaint);
            strokePaint.setShader(new LinearGradient(
                    tmpRect.left, tmpRect.top, tmpRect.right, tmpRect.top,
                    withAlpha(c1, 0.68f), withAlpha(c2, 0.68f), Shader.TileMode.CLAMP
            ));
            canvas.drawLine(tmpRect.left + dp(10f), tmpRect.top + dp(0.75f), tmpRect.right - dp(10f), tmpRect.top + dp(0.75f), strokePaint);
            strokePaint.setShader(null);

            float ky = tmpRect.bottom - dp(2.4f);
            int ki = 0;
            for (float kx = tmpRect.left + dp(10f); kx < tmpRect.right - dp(20f); kx += dp(5.2f), ki++) {
                boolean big = (ki % 3 == 0);
                fillPaint.setColor(withAlpha(c2, big ? 0.68f : 0.34f));
                canvas.drawRect(kx, ky, kx + (big ? dp(2.4f) : dp(1.4f)), ky + dp(1.3f), fillPaint);
            }
            fillPaint.setColor(withAlpha(c2, 0.90f));
            canvas.drawRoundRect(tmpRect.right - dp(16f), ky - dp(0.2f), tmpRect.right - dp(11.5f), ky + dp(1.5f), dp(0.7f), dp(0.7f), fillPaint);
            fillPaint.setColor(withAlpha(c1, 0.92f));
            canvas.drawRoundRect(tmpRect.right - dp(10f), ky - dp(0.2f), tmpRect.right - dp(5.5f), ky + dp(1.5f), dp(0.7f), dp(0.7f), fillPaint);
        }
    }

    private void drawTetoChimera(Canvas canvas, float w, float h, float corner, AppTheme th, int c1, int c2,
                                 float panelOp, float texOp, Mode mode,
                                 float pLeft, float pTop, float pBot, float dTop, float dBot) {
        final Paint fillPaint = ctx.fillPaint;
        final Paint strokePaint = ctx.strokePaint;
        final TextPaint textPaint = ctx.textPaint;
        final RectF tmpRect = ctx.tmpRect;

        fillPaint.setShader(null);
        strokePaint.setShader(null);

        // Fine tailored crimson/gold coat pinstripe diagonal weave
        strokePaint.setStrokeWidth(dp(0.6f));
        strokePaint.setColor(withAlpha(c2, 0.042f * texOp));
        float step = dp(12f);
        for (float sx = -h; sx < w + h; sx += step) {
            canvas.drawLine(sx, 0f, sx + h * 0.48f, h, strokePaint);
        }

        // Tailored double-stitched brass military-coat piping along top edge
        float trimPad = Math.max(dp(12f), corner * 0.85f);
        if (w > trimPad * 2f + dp(8f)) {
            strokePaint.setStrokeWidth(dp(1.1f));
            strokePaint.setColor(withAlpha(c2, 0.72f));
            canvas.drawLine(trimPad, dp(2.2f), w - trimPad, dp(2.2f), strokePaint);
            strokePaint.setStrokeWidth(dp(0.8f));
            strokePaint.setColor(withAlpha(c1, 0.65f));
            for (float dx = trimPad + dp(2f); dx < w - trimPad - dp(4f); dx += dp(6.5f)) {
                canvas.drawLine(dx, dp(4.0f), dx + dp(3.2f), dp(4.0f), strokePaint);
            }
        }

        if (mode == Mode.CARD) {
            // Row 1 Velvet Plaque with double border, brass corner brackets, "0401" badge & mini Baguette
            tmpRect.set(pLeft, pTop, w - dp(58f), pBot);
            fillPaint.setColor(ctx.retintColor(rgba(38, 13, 21, Math.min(0.92f, 0.74f * panelOp)), lerpColor(Color.rgb(28, 12, 16), c1, 0.24f), 0.85f));
            canvas.drawRoundRect(tmpRect, dp(7f), dp(7f), fillPaint);
            strokePaint.setStrokeWidth(dp(0.95f));
            strokePaint.setColor(withAlpha(c2, 0.56f));
            canvas.drawRoundRect(tmpRect, dp(7f), dp(7f), strokePaint);
            // Inner crimson hairline trim
            strokePaint.setStrokeWidth(dp(0.6f));
            strokePaint.setColor(withAlpha(c1, 0.34f));
            canvas.drawRoundRect(tmpRect.left + dp(1.8f), tmpRect.top + dp(1.8f), tmpRect.right - dp(1.8f), tmpRect.bottom - dp(1.8f), dp(5.5f), dp(5.5f), strokePaint);

            // Brass corner brackets
            float brk = dp(4.5f);
            strokePaint.setStrokeWidth(dp(1.2f));
            strokePaint.setColor(withAlpha(c2, 0.88f));
            canvas.drawLine(tmpRect.left + dp(1f), tmpRect.top + brk, tmpRect.left + dp(1f), tmpRect.top + dp(1f), strokePaint);
            canvas.drawLine(tmpRect.left + dp(1f), tmpRect.top + dp(1f), tmpRect.left + brk, tmpRect.top + dp(1f), strokePaint);
            canvas.drawLine(tmpRect.right - brk, tmpRect.bottom - dp(1f), tmpRect.right - dp(1f), tmpRect.bottom - dp(1f), strokePaint);
            canvas.drawLine(tmpRect.right - dp(1f), tmpRect.bottom - dp(1f), tmpRect.right - dp(1f), tmpRect.bottom - brk, strokePaint);

            // "0401" SynthV Chimera serial badge top-right of plaque
            textPaint.setTypeface(tfBold(th));
            textPaint.setTextSize(dp(6.8f));
            textPaint.setTextAlign(Paint.Align.RIGHT);
            textPaint.setColor(withAlpha(c2, 0.94f));
            float bRight = tmpRect.right - dp(4.5f);
            float bBase = tmpRect.top + dp(9.0f);
            canvas.drawText("0401", bRight, bBase, textPaint);
            strokePaint.setStrokeWidth(dp(0.75f));
            strokePaint.setColor(withAlpha(c1, 0.82f));
            canvas.drawLine(bRight - dp(16f), bBase + dp(1.8f), bRight, bBase + dp(1.8f), strokePaint);

            // Iconic miniature Golden French Baguette in bottom-right of plaque
            float bgX = tmpRect.right - dp(10.5f);
            float bgY = tmpRect.bottom - dp(6.8f);
            int sc = canvas.save();
            canvas.rotate(-22f, bgX, bgY);
            float rx = dp(5.5f), ry = dp(2.2f);
            fillPaint.setColor(withAlpha(c2, 0.94f));
            canvas.drawOval(bgX - rx, bgY - ry, bgX + rx, bgY + ry, fillPaint);
            strokePaint.setStrokeWidth(dp(0.75f));
            strokePaint.setColor(rgba(82, 36, 10, 0.88f));
            canvas.drawOval(bgX - rx, bgY - ry, bgX + rx, bgY + ry, strokePaint);
            // 3 diagonal bakery crust score slashes
            strokePaint.setStrokeWidth(dp(0.75f));
            strokePaint.setColor(rgba(115, 46, 10, 0.90f));
            for (int si = -1; si <= 1; si++) {
                float sx = bgX + si * dp(2.4f);
                canvas.drawLine(sx - dp(0.7f), bgY - dp(1.3f), sx + dp(0.7f), bgY + dp(1.3f), strokePaint);
            }
            canvas.restoreToCount(sc);

            // Row 3 Velvet & Brass Coat-Rivet Mixing Dock
            tmpRect.set(dp(6f), dTop, w - dp(6f), dBot);
            fillPaint.setColor(ctx.retintColor(rgba(33, 13, 20, Math.min(0.94f, 0.78f * panelOp)), lerpColor(Color.rgb(24, 10, 15), c1, 0.22f), 0.85f));
            canvas.drawRoundRect(tmpRect, dp(8.5f), dp(8.5f), fillPaint);
            strokePaint.setStrokeWidth(dp(0.95f));
            strokePaint.setColor(withAlpha(c2, 0.56f));
            canvas.drawRoundRect(tmpRect, dp(8.5f), dp(8.5f), strokePaint);
            strokePaint.setStrokeWidth(dp(0.65f));
            strokePaint.setColor(withAlpha(c1, 0.30f));
            canvas.drawRoundRect(tmpRect.left + dp(2f), tmpRect.top + dp(2f), tmpRect.right - dp(2f), tmpRect.bottom - dp(2f), dp(6.8f), dp(6.8f), strokePaint);

            // 4 Brass coat-button rivets in corners of dock
            float[] rxPts = new float[]{tmpRect.left + dp(5f), tmpRect.right - dp(5f), tmpRect.left + dp(5f), tmpRect.right - dp(5f)};
            float[] ryPts = new float[]{tmpRect.top + dp(5f), tmpRect.top + dp(5f), tmpRect.bottom - dp(5f), tmpRect.bottom - dp(5f)};
            for (int i = 0; i < 4; i++) {
                fillPaint.setColor(withAlpha(c2, 0.88f));
                canvas.drawCircle(rxPts[i], ryPts[i], dp(1.5f), fillPaint);
                fillPaint.setColor(rgba(61, 20, 26, 0.90f));
                canvas.drawCircle(rxPts[i], ryPts[i], dp(0.55f), fillPaint);
            }
        }
    }

    private void drawNeruPhone(Canvas canvas, float w, float h, float corner, AppTheme th, int c1, int c2,
                               float panelOp, float texOp, Mode mode,
                               float pLeft, float pTop, float pBot, float dTop, float dBot) {
        final Paint fillPaint = ctx.fillPaint;
        final Paint strokePaint = ctx.strokePaint;
        final TextPaint textPaint = ctx.textPaint;
        final RectF tmpRect = ctx.tmpRect;

        fillPaint.setShader(null);
        strokePaint.setShader(null);

        // Retro horizontal LCD scanlines across matte graphite chassis
        strokePaint.setStrokeWidth(dp(0.55f));
        strokePaint.setColor(rgba(255, 245, 178, 0.036f * texOp));
        for (float sy = dp(3.5f); sy < h - dp(2f); sy += dp(3.5f)) {
            canvas.drawLine(dp(2.5f), sy, w - dp(2.5f), sy, strokePaint);
        }

        // Street caution chevrons (///) tucked in bottom-left corner
        strokePaint.setStrokeWidth(dp(1.9f));
        strokePaint.setColor(withAlpha(c1, 0.16f * texOp));
        for (int i = 0; i < 4; i++) {
            float cx0 = dp(8f) + i * dp(6.2f);
            canvas.drawLine(cx0, h - dp(9f), cx0 + dp(3.8f), h - dp(2.2f), strokePaint);
        }

        if (mode == Mode.CARD) {
            // Top 2007 Keitai status bar: 4 signal bars + amber MAIL LED + 3-cell battery
            float hdrX = Math.max(dp(10f), corner * 0.72f);
            float hdrR = w - hdrX;
            fillPaint.setColor(rgba(10, 11, 13, 0.86f));
            tmpRect.set(hdrX, dp(1.5f), hdrR, dp(7.6f));
            canvas.drawRoundRect(tmpRect, dp(2f), dp(2f), fillPaint);
            strokePaint.setStrokeWidth(dp(0.65f));
            strokePaint.setColor(withAlpha(c1, 0.45f));
            canvas.drawRoundRect(tmpRect, dp(2f), dp(2f), strokePaint);
            // 4 ascending signal bars
            fillPaint.setColor(withAlpha(c1, 0.92f));
            for (int bi = 0; bi < 4; bi++) {
                float bh = dp(1.4f + bi * 0.85f);
                float bx = hdrX + dp(4.5f) + bi * dp(2.1f);
                canvas.drawRect(bx, dp(6.5f) - bh, bx + dp(1.3f), dp(6.5f), fillPaint);
            }
            // Amber MAIL LED next to signal
            fillPaint.setColor(withAlpha(c2, 0.90f));
            canvas.drawRect(hdrX + dp(15f), dp(3.5f), hdrX + dp(19f), dp(5.8f), fillPaint);
            // Right 3-cell Keitai battery icon
            float btx = hdrR - dp(14.5f);
            strokePaint.setStrokeWidth(dp(0.75f));
            strokePaint.setColor(withAlpha(c1, 0.88f));
            canvas.drawRect(btx, dp(2.9f), btx + dp(8.8f), dp(6.3f), strokePaint);
            fillPaint.setColor(withAlpha(c1, 0.88f));
            canvas.drawRect(btx + dp(9.0f), dp(3.8f), btx + dp(10.2f), dp(5.4f), fillPaint);
            for (int ci = 0; ci < 3; ci++) {
                fillPaint.setColor(withAlpha(ci == 2 ? c2 : c1, 0.94f));
                canvas.drawRect(btx + dp(1.2f) + ci * dp(2.3f), dp(3.8f), btx + dp(3.0f) + ci * dp(2.3f), dp(5.4f), fillPaint);
            }

            // Row 1 Backlit Angular Keitai LCD Screen Plaque
            tmpRect.set(pLeft, pTop, w - dp(58f), pBot);
            fillPaint.setColor(ctx.retintColor(rgba(13, 15, 13, Math.min(0.95f, 0.82f * panelOp)), lerpColor(Color.rgb(12, 14, 14), c1, 0.16f), 0.85f));
            canvas.drawRoundRect(tmpRect, dp(4.2f), dp(4.2f), fillPaint);
            // Subtle yellow LCD backlight wash along top edge
            fillPaint.setShader(new LinearGradient(
                    tmpRect.left, tmpRect.top, tmpRect.left, tmpRect.bottom,
                    withAlpha(c1, 0.13f), Color.TRANSPARENT, Shader.TileMode.CLAMP
            ));
            canvas.drawRoundRect(tmpRect, dp(4.2f), dp(4.2f), fillPaint);
            fillPaint.setShader(null);
            strokePaint.setStrokeWidth(dp(1.0f));
            strokePaint.setColor(withAlpha(c1, 0.72f));
            canvas.drawRoundRect(tmpRect, dp(4.2f), dp(4.2f), strokePaint);
            // Top-left yellow industrial tab
            fillPaint.setColor(withAlpha(c1, 0.94f));
            canvas.drawRect(tmpRect.left, tmpRect.top, tmpRect.left + dp(13f), tmpRect.top + dp(1.9f), fillPaint);

            // "BEEP" tag top-right of LCD
            textPaint.setTypeface(tfBold(th));
            textPaint.setTextSize(dp(6.0f));
            textPaint.setTextAlign(Paint.Align.RIGHT);
            textPaint.setColor(withAlpha(c2, 0.92f));
            canvas.drawText("BEEP", tmpRect.right - dp(4.0f), tmpRect.top + dp(7.6f), textPaint);

            // Iconic miniature Yellow Keitai Flip Phone tucked in bottom-right of LCD plaque
            float cxP = tmpRect.right - dp(9.5f);
            float cyP = tmpRect.bottom - dp(8.8f);
            int sc = canvas.save();
            canvas.rotate(-12f, cxP, cyP);
            float pw = dp(6.8f);
            float ph = dp(12.2f);
            float xP = cxP - pw * 0.5f;
            float yP = cyP - ph * 0.5f;
            int dkBd = rgba(20, 18, 12, 0.94f);
            // Antenna stub + amber tip
            fillPaint.setColor(dkBd);
            canvas.drawRoundRect(xP + pw - dp(1.9f), yP - dp(2.4f), xP + pw - dp(0.7f), yP + dp(0.4f), dp(0.5f), dp(0.5f), fillPaint);
            fillPaint.setColor(withAlpha(c2, 0.96f));
            canvas.drawCircle(xP + pw - dp(1.3f), yP - dp(2.5f), dp(0.85f), fillPaint);
            // Upper lid body
            float lidH = ph * 0.52f;
            fillPaint.setColor(withAlpha(c1, 0.98f));
            canvas.drawRoundRect(xP, yP, xP + pw, yP + lidH, dp(1.4f), dp(1.4f), fillPaint);
            strokePaint.setStrokeWidth(dp(0.7f));
            strokePaint.setColor(dkBd);
            canvas.drawRoundRect(xP, yP, xP + pw, yP + lidH, dp(1.4f), dp(1.4f), strokePaint);
            // Recessed dark mini LCD screen + 2 yellow text lines
            fillPaint.setColor(rgba(20, 30, 20, 0.96f));
            canvas.drawRoundRect(xP + dp(1.0f), yP + dp(1.6f), xP + pw - dp(1.0f), yP + lidH - dp(1.0f), dp(0.6f), dp(0.6f), fillPaint);
            strokePaint.setStrokeWidth(dp(0.6f));
            strokePaint.setColor(withAlpha(c1, 0.86f));
            canvas.drawLine(xP + dp(1.6f), yP + dp(2.7f), xP + pw - dp(1.8f), yP + dp(2.7f), strokePaint);
            canvas.drawLine(xP + dp(1.6f), yP + dp(3.9f), xP + pw - dp(2.6f), yP + dp(3.9f), strokePaint);
            // Lower keypad body + flip hinge
            float botY = yP + lidH + dp(0.25f);
            fillPaint.setColor(withAlpha(c1, 0.98f));
            canvas.drawRoundRect(xP + dp(0.15f), botY, xP + pw - dp(0.15f), yP + ph, dp(1.3f), dp(1.3f), fillPaint);
            strokePaint.setColor(dkBd);
            canvas.drawRoundRect(xP + dp(0.15f), botY, xP + pw - dp(0.15f), yP + ph, dp(1.3f), dp(1.3f), strokePaint);
            fillPaint.setColor(dkBd);
            canvas.drawRect(xP - dp(0.15f), cyP, xP + pw + dp(0.15f), cyP + dp(0.95f), fillPaint);
            // Green/amber call buttons + 3x3 keypad dot matrix
            fillPaint.setColor(rgba(46, 199, 87, 0.92f));
            canvas.drawRect(xP + dp(1.0f), botY + dp(1.0f), xP + dp(2.3f), botY + dp(1.75f), fillPaint);
            fillPaint.setColor(withAlpha(c2, 0.96f));
            canvas.drawRect(xP + pw - dp(2.3f), botY + dp(1.0f), xP + pw - dp(1.0f), botY + dp(1.75f), fillPaint);
            fillPaint.setColor(rgba(30, 28, 20, 0.88f));
            for (int kr = 0; kr < 3; kr++) {
                for (int kc = 0; kc < 3; kc++) {
                    float kx = xP + dp(1.2f) + kc * dp(1.6f);
                    float ky = botY + dp(2.2f) + kr * dp(1.1f);
                    canvas.drawRect(kx, ky, kx + dp(1.0f), ky + dp(0.68f), fillPaint);
                }
            }
            canvas.restoreToCount(sc);

            // Row 3 Physical Flip-Phone Numeric Keypad Tray Dock
            tmpRect.set(dp(6f), dTop, w - dp(6f), dBot);
            fillPaint.setColor(ctx.retintColor(rgba(15, 15, 20, Math.min(0.95f, 0.84f * panelOp)), lerpColor(Color.rgb(14, 15, 18), c1, 0.16f), 0.85f));
            canvas.drawRoundRect(tmpRect, dp(6f), dp(6f), fillPaint);
            // Glowing yellow-amber flip hinge seam across top of dock
            fillPaint.setShader(new LinearGradient(
                    tmpRect.left + dp(5f), tmpRect.top, tmpRect.right - dp(5f), tmpRect.top,
                    new int[]{withAlpha(c1, 0.90f), withAlpha(c2, 0.84f), withAlpha(c1, 0.90f)},
                    new float[]{0f, 0.5f, 1f}, Shader.TileMode.CLAMP
            ));
            canvas.drawRect(tmpRect.left + dp(5f), tmpRect.top, tmpRect.right - dp(5f), tmpRect.top + dp(1.7f), fillPaint);
            fillPaint.setShader(null);
            strokePaint.setStrokeWidth(dp(0.95f));
            strokePaint.setColor(withAlpha(c1, 0.54f));
            canvas.drawRoundRect(tmpRect, dp(6f), dp(6f), strokePaint);
            // Vertical tactile keypad divider grooves
            strokePaint.setStrokeWidth(dp(0.7f));
            strokePaint.setColor(withAlpha(c1, 0.12f));
            for (int col = 1; col < 6; col++) {
                float gxc = tmpRect.left + tmpRect.width() * (col / 6f);
                canvas.drawLine(gxc, tmpRect.top + dp(3.5f), gxc, tmpRect.bottom - dp(3.5f), strokePaint);
            }
        } else {
            // Compact Pill mode: crisp electric-yellow top bumper stripe
            float topPad = Math.max(dp(11f), corner * 0.8f);
            if (w > topPad * 2f + dp(6f)) {
                fillPaint.setColor(withAlpha(c1, 0.92f));
                canvas.drawRect(topPad, dp(1.3f), w - topPad, dp(2.9f), fillPaint);
            }
        }
    }
}
