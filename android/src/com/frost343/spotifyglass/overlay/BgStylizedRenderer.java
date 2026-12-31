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
final class BgStylizedRenderer {
    private final OverlayRenderContext ctx;

    BgStylizedRenderer(OverlayRenderContext ctx) {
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
            if (th.bg == AppTheme.BgStyle.CYBER_HUD) {
                // Subtle horizontal scanlines
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.6f));
                strokePaint.setColor(rgba(166, 198, 255, 0.055f * texOp));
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
                strokePaint.setColor(withAlpha(c1, 0.18f * texOp));
                fillPaint.setShader(null);
                fillPaint.setColor(withAlpha(c1, 0.26f * texOp));
                canvas.drawLine(w - dp(32f), dp(9f), w - dp(16f), dp(9f), strokePaint);
                canvas.drawLine(w - dp(16f), dp(9f), w - dp(10f), dp(15f), strokePaint);
                canvas.drawLine(w - dp(10f), dp(15f), w - dp(10f), Math.max(dp(18f), h * 0.48f), strokePaint);
                canvas.drawCircle(w - dp(32f), dp(9f), dp(1.5f), fillPaint);
                strokePaint.setColor(withAlpha(c2, 0.16f * texOp));
                fillPaint.setColor(withAlpha(c2, 0.24f * texOp));
                canvas.drawLine(w - dp(38f), h - dp(9f), w - dp(19f), h - dp(9f), strokePaint);
                canvas.drawLine(w - dp(19f), h - dp(9f), w - dp(13f), h - dp(15f), strokePaint);
                canvas.drawCircle(w - dp(38f), h - dp(9f), dp(1.5f), fillPaint);
                // 3 subtle vertical telemetry data columns on right margin
                if (h >= dp(40f)) {
                    for (int ci = 0; ci < 3; ci++) {
                        float rx = w - dp(6.8f) + ci * dp(1.7f);
                        float ry0 = dp(18f) + ci * dp(4f);
                        float ry1 = Math.min(h - dp(16f), ry0 + dp(18f) - ci * dp(3f));
                        fillPaint.setColor(withAlpha(ci == 1 ? c2 : c1, 0.22f * texOp));
                        for (float yy = ry0; yy < ry1; yy += dp(3.2f)) {
                            canvas.drawRect(rx, yy, rx + dp(1.0f), yy + dp(1.8f), fillPaint);
                        }
                    }
                }
                if (mode == Mode.CARD) {
                    tmpRect.set(pLeft, pTop, w - dp(58f), pBot);
                    fillPaint.setColor(ctx.retintColor(rgba(10, 13, 28, Math.min(0.92f, 0.72f * panelOp)), lerpColor(Color.rgb(12, 14, 22), c1, 0.22f), 0.85f));
                    canvas.drawRoundRect(tmpRect, dp(2.5f), dp(2.5f), fillPaint);
                    // Subtle phosphor top sheen inside Row 1 HUD
                    fillPaint.setColor(withAlpha(c1, Math.min(0.24f, 0.10f * panelOp)));
                    canvas.drawRect(tmpRect.left + dp(1f), tmpRect.top + dp(1f), tmpRect.right - dp(1f), tmpRect.top + dp(5f), fillPaint);
                    strokePaint.setStrokeWidth(dp(0.85f));
                    strokePaint.setColor(withAlpha(c1, 0.52f));
                    canvas.drawRoundRect(tmpRect, dp(2.5f), dp(2.5f), strokePaint);
                    // Dual c1 / c2 status bars top-right
                    fillPaint.setColor(withAlpha(c1, 0.90f));
                    canvas.drawRect(tmpRect.right - dp(16f), tmpRect.top + dp(3f), tmpRect.right - dp(11.5f), tmpRect.top + dp(4.5f), fillPaint);
                    fillPaint.setColor(withAlpha(c2, 0.92f));
                    canvas.drawRect(tmpRect.right - dp(10f), tmpRect.top + dp(3f), tmpRect.right - dp(2.5f), tmpRect.top + dp(4.5f), fillPaint);

                    tmpRect.set(dp(6f), dTop, w - dp(6f), dBot);
                    fillPaint.setColor(ctx.retintColor(rgba(10, 13, 26, Math.min(0.92f, 0.72f * panelOp)), lerpColor(Color.rgb(12, 14, 22), c2, 0.22f), 0.85f));
                    canvas.drawRoundRect(tmpRect, dp(2.5f), dp(2.5f), fillPaint);
                    strokePaint.setColor(withAlpha(c2, 0.38f));
                    canvas.drawRoundRect(tmpRect, dp(2.5f), dp(2.5f), strokePaint);
                    // c1 -> c2 neon top edge line
                    strokePaint.setStrokeWidth(dp(1.0f));
                    strokePaint.setShader(new LinearGradient(
                            tmpRect.left, tmpRect.top, tmpRect.right, tmpRect.top,
                            withAlpha(c1, 0.72f), withAlpha(c2, 0.72f), Shader.TileMode.CLAMP
                    ));
                    canvas.drawLine(tmpRect.left + dp(6f), tmpRect.top + dp(0.75f), tmpRect.right - dp(6f), tmpRect.top + dp(0.75f), strokePaint);
                    strokePaint.setShader(null);
                    strokePaint.setColor(withAlpha(c1, 0.75f));
                    canvas.drawLine(tmpRect.left + dp(1.8f), tmpRect.top + dp(1.8f), tmpRect.left + dp(6.5f), tmpRect.top + dp(1.8f), strokePaint);
                    canvas.drawLine(tmpRect.right - dp(6.5f), tmpRect.bottom - dp(1.8f), tmpRect.right - dp(1.8f), tmpRect.bottom - dp(1.8f), strokePaint);
                }
            } else if (th.bg == AppTheme.BgStyle.VINTAGE_DECK) {
                // Subtle horizontal brushed-metal texture lines
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.6f));
                strokePaint.setColor(rgba(242, 204, 140, 0.045f * texOp));
                float step = dp(4.5f);
                for (float sy = step; sy < h; sy += step) {
                    canvas.drawLine(0f, sy, w, sy, strokePaint);
                }
                // Recessed warm-amber VFD display window + Hi-Fi Console Bezel in Card/Settings
                if (mode == Mode.CARD) {
                    tmpRect.set(pLeft, pTop - dp(1f), w - dp(58f), pBot - dp(1f));
                    fillPaint.setShader(null);
                    fillPaint.setColor(ctx.retintColor(rgba(16, 12, 8, Math.min(0.90f, 0.68f * panelOp)), lerpColor(Color.rgb(16, 14, 18), c1, 0.22f), 0.85f));
                    canvas.drawRoundRect(tmpRect, dp(3.5f), dp(3.5f), fillPaint);
                    // Warm phosphor top sheen inside VFD
                    fillPaint.setColor(withAlpha(c1, Math.min(0.22f, 0.09f * panelOp)));
                    canvas.drawRect(tmpRect.left + dp(1f), tmpRect.top + dp(1f), tmpRect.right - dp(1f), tmpRect.top + dp(5f), fillPaint);
                    strokePaint.setStrokeWidth(dp(0.8f));
                    strokePaint.setColor(withAlpha(c1, 0.42f));
                    canvas.drawRoundRect(tmpRect, dp(3.5f), dp(3.5f), strokePaint);
                    // Stereo L/R LEDs top-right of VFD
                    fillPaint.setColor(withAlpha(c1, 0.92f));
                    canvas.drawCircle(tmpRect.right - dp(9.5f), tmpRect.top + dp(5f), dp(1.15f), fillPaint);
                    fillPaint.setColor(withAlpha(c2, 0.85f));
                    canvas.drawCircle(tmpRect.right - dp(5.5f), tmpRect.top + dp(5f), dp(1.15f), fillPaint);

                    // Row 3 Hi-Fi Console Bezel
                    tmpRect.set(dp(6f), dTop, w - dp(6f), dBot);
                    fillPaint.setColor(ctx.retintColor(rgba(20, 15, 11, Math.min(0.90f, 0.68f * panelOp)), lerpColor(Color.rgb(16, 14, 18), c2, 0.22f), 0.85f));
                    canvas.drawRoundRect(tmpRect, dp(4f), dp(4f), fillPaint);
                    strokePaint.setColor(withAlpha(c1, 0.34f));
                    canvas.drawRoundRect(tmpRect, dp(4f), dp(4f), strokePaint);
                    strokePaint.setColor(withAlpha(c1, 0.34f));
                    canvas.drawLine(tmpRect.left + dp(8f), tmpRect.top + dp(0.8f), tmpRect.right - dp(8f), tmpRect.top + dp(0.8f), strokePaint);
                }
                // 4 Brass corner screws/rivets (corner-safe inset)
                float ins = Math.max(dp(5.5f), corner * 0.48f);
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
                strokePaint.setColor(rgba(255, 255, 255, 0.08f * texOp));
                canvas.drawLine(w * 0.15f, -dp(6f), w * 0.45f, h + dp(6f), strokePaint);
                strokePaint.setStrokeWidth(dp(10f));
                strokePaint.setColor(rgba(255, 255, 255, 0.055f * texOp));
                canvas.drawLine(w * 0.58f, -dp(6f), w * 0.82f, h + dp(6f), strokePaint);

                // Iconic upper-half glossy white Aero sheen
                float glossH = h * 0.46f;
                fillPaint.setShader(null);
                fillPaint.setColor(rgba(255, 255, 255, 0.14f * lerp(0.55f, 1.0f, opNorm)));
                canvas.drawRect(0f, 0f, w, glossH, fillPaint);
                strokePaint.setStrokeWidth(dp(0.75f));
                strokePaint.setColor(rgba(255, 255, 255, 0.18f));
                canvas.drawLine(0f, glossH, w, glossH, strokePaint);

                if (mode == Mode.CARD) {
                    // WMP 12 frosted glass Row 1 plaque
                    tmpRect.set(pLeft, pTop, w - dp(58f), pBot);
                    fillPaint.setColor(ctx.retintColor(rgba(18, 46, 72, Math.min(0.78f, 0.44f * panelOp)), lerpColor(Color.rgb(18, 28, 44), c1, 0.32f), 0.85f));
                    canvas.drawRoundRect(tmpRect, dp(6f), dp(6f), fillPaint);
                    fillPaint.setColor(rgba(255, 255, 255, Math.min(0.24f, 0.10f * panelOp)));
                    canvas.drawRoundRect(tmpRect.left + dp(1f), tmpRect.top + dp(1f), tmpRect.right - dp(1f), tmpRect.top + dp(16f), dp(5f), dp(5f), fillPaint);
                    strokePaint.setStrokeWidth(dp(0.8f));
                    strokePaint.setColor(rgba(219, 245, 255, 0.44f));
                    canvas.drawRoundRect(tmpRect, dp(6f), dp(6f), strokePaint);

                    // WMP 12 frosted glass Row 3 dock
                    tmpRect.set(dp(6f), dTop, w - dp(6f), dBot);
                    fillPaint.setColor(ctx.retintColor(rgba(14, 38, 62, Math.min(0.82f, 0.48f * panelOp)), lerpColor(Color.rgb(16, 26, 40), c2, 0.32f), 0.85f));
                    canvas.drawRoundRect(tmpRect, dp(8f), dp(8f), fillPaint);
                    strokePaint.setColor(rgba(219, 245, 255, 0.46f));
                    canvas.drawRoundRect(tmpRect, dp(8f), dp(8f), strokePaint);
                    strokePaint.setColor(rgba(255, 255, 255, 0.46f));
                    canvas.drawLine(tmpRect.left + dp(10f), tmpRect.top + dp(0.8f), tmpRect.right - dp(10f), tmpRect.top + dp(0.8f), strokePaint);
                }
            } else if (th.bg == AppTheme.BgStyle.WHATSAPP) {
                // Faint WhatsApp chat-wallpaper staggered micro-dot pattern
                fillPaint.setShader(null);
                fillPaint.setColor(rgba(233, 237, 239, 0.045f * texOp));
                float step = dp(14f);
                int row = 0;
                for (float sy = dp(7f); sy < h; sy += step, row++) {
                    float off = (row % 2 == 1) ? step * 0.5f : 0f;
                    for (float sx = dp(7f) + off; sx < w; sx += step) {
                        canvas.drawCircle(sx, sy, dp(0.9f), fillPaint);
                    }
                }
                // Outgoing WhatsApp voice-note bubble framing Row 1 & Row 2 in Card/Settings
                if (mode == Mode.CARD) {
                    tmpRect.set(dp(6f), dp(6f), w - dp(6f), dTop - dp(1f));
                    fillPaint.setColor(ctx.retintColor(rgba(0, 92, 75, Math.min(0.84f, 0.42f * panelOp)), lerpColor(Color.rgb(12, 24, 28), c1, 0.36f), 0.90f));
                    canvas.drawRoundRect(tmpRect, dp(10f), dp(10f), fillPaint);
                    strokePaint.setShader(null);
                    strokePaint.setStrokeWidth(dp(0.85f));
                    strokePaint.setColor(withAlpha(c1, 0.26f));
                    canvas.drawRoundRect(tmpRect, dp(10f), dp(10f), strokePaint);
                    // Signature WhatsApp blue double checkmarks (✓✓) left of total timestamp
                    strokePaint.setStrokeWidth(dp(1.05f));
                    strokePaint.setColor(withAlpha(c2, 0.95f));
                    float bx = w - dp(39f);
                    float by = dTop - dp(4.5f);
                    canvas.drawLine(bx, by, bx + dp(1.8f), by + dp(1.9f), strokePaint);
                    canvas.drawLine(bx + dp(1.8f), by + dp(1.9f), bx + dp(5.0f), by - dp(1.8f), strokePaint);
                    canvas.drawLine(bx + dp(3.0f), by, bx + dp(4.8f), by + dp(1.9f), strokePaint);
                    canvas.drawLine(bx + dp(4.8f), by + dp(1.9f), bx + dp(8.0f), by - dp(1.8f), strokePaint);
                }
            } else if (th.bg == AppTheme.BgStyle.YT_MUSIC) {
                // Iconic YouTube Music Red Play-Disc watermark right background
                float dcx = w - dp(21f), dcy = h * 0.56f;
                fillPaint.setShader(null);
                fillPaint.setColor(withAlpha(c1, 0.11f * texOp));
                canvas.drawCircle(dcx, dcy, dp(16f), fillPaint);
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.85f));
                strokePaint.setColor(rgba(255, 255, 255, 0.12f * texOp));
                canvas.drawCircle(dcx, dcy, dp(10.5f), strokePaint);
                iconPath.reset();
                iconPath.moveTo(dcx - dp(2.6f), dcy - dp(3.8f));
                iconPath.lineTo(dcx + dp(4.3f), dcy);
                iconPath.lineTo(dcx - dp(2.6f), dcy + dp(3.8f));
                iconPath.close();
                fillPaint.setColor(rgba(255, 255, 255, 0.16f * texOp));
                canvas.drawPath(iconPath, fillPaint);
                // Crisp 1.8dp YouTube Red top hairline bar
                fillPaint.setColor(withAlpha(c1, 0.88f));
                float barInset = dp(10f);
                if (w > barInset * 2f + dp(4f)) {
                    canvas.drawRect(barInset, dp(0.8f), w - barInset, dp(2.6f), fillPaint);
                }
                if (mode == Mode.CARD) {
                    tmpRect.set(pLeft, pTop, w - dp(58f), pBot);
                    fillPaint.setColor(ctx.retintColor(rgba(20, 20, 23, Math.min(0.90f, 0.68f * panelOp)), lerpColor(Color.rgb(16, 16, 22), c1, 0.20f), 0.85f));
                    canvas.drawRoundRect(tmpRect, dp(6f), dp(6f), fillPaint);
                    strokePaint.setStrokeWidth(dp(0.8f));
                    strokePaint.setColor(rgba(255, 255, 255, 0.12f));
                    canvas.drawRoundRect(tmpRect, dp(6f), dp(6f), strokePaint);
                    tmpRect.set(tmpRect.right - dp(11f), tmpRect.top + dp(3.6f), tmpRect.right - dp(3.6f), tmpRect.top + dp(5.5f));
                    fillPaint.setColor(withAlpha(c1, 0.90f));
                    canvas.drawRoundRect(tmpRect, dp(1f), dp(1f), fillPaint);

                    tmpRect.set(dp(6f), dTop, w - dp(6f), dBot);
                    fillPaint.setColor(ctx.retintColor(rgba(26, 26, 28, Math.min(0.92f, 0.72f * panelOp)), lerpColor(Color.rgb(18, 18, 24), c2, 0.20f), 0.85f));
                    canvas.drawRoundRect(tmpRect, dp(8f), dp(8f), fillPaint);
                    strokePaint.setColor(rgba(255, 255, 255, 0.12f));
                    canvas.drawRoundRect(tmpRect, dp(8f), dp(8f), strokePaint);
                    fillPaint.setColor(withAlpha(c1, 0.42f));
                    canvas.drawRect(tmpRect.left + dp(9f), tmpRect.top, tmpRect.right - dp(9f), tmpRect.top + dp(1.1f), fillPaint);
                }
            } else if (th.bg == AppTheme.BgStyle.SILVER_FILIGREE) {
                // Static ornate Victorian filigree frame (animated meshing gears draw live in OverlayBackgroundRenderer)
                strokePaint.setShader(null);
                fillPaint.setShader(null);
                // Double baroque filigree border
                float ins = dp(3.5f);
                tmpRect.set(ins, ins, w - ins, h - ins);
                strokePaint.setStrokeWidth(dp(0.85f));
                strokePaint.setColor(ctx.retintColor(rgba(219, 230, 245, 0.30f), withAlpha(c1, 0.34f), 0.85f));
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
                strokePaint.setColor(ctx.retintColor(rgba(224, 235, 250, 0.48f), withAlpha(c1, 0.56f), 0.85f));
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
                // Ornate 4-corner Victorian rosettes (corner-safe inset)
                if (h >= dp(30f)) {
                    strokePaint.setColor(withAlpha(c2, 0.82f));
                    strokePaint.setStrokeWidth(dp(0.95f));
                    fillPaint.setColor(rgba(242, 247, 255, 0.90f));
                    float dr = dp(2.3f);
                    float rIns = Math.max(ins + dp(2.2f), corner * 0.44f);
                    float[] xs = new float[]{rIns, w - rIns};
                    float[] ys = new float[]{rIns, h - rIns};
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
                            canvas.drawLine(dx + sx * dr, dy + sy * dr, dx + sx * (dr + dp(2.0f)), dy + sy * (dr + dp(2.0f)), strokePaint);
                            canvas.drawCircle(dx, dy, dp(0.75f), fillPaint);
                        }
                    }
                }
                // Case-file velvet nameplate plaque + Victorian Row 3 Console Dock in Card/Settings
                if (mode == Mode.CARD) {
                    tmpRect.set(pLeft, pTop, w - dp(58f), pBot);
                    fillPaint.setColor(ctx.retintColor(rgba(13, 18, 33, Math.min(0.88f, 0.62f * panelOp)), lerpColor(Color.rgb(12, 16, 26), c1, 0.22f), 0.85f));
                    canvas.drawRoundRect(tmpRect, dp(4.5f), dp(4.5f), fillPaint);
                    strokePaint.setStrokeWidth(dp(0.8f));
                    strokePaint.setColor(ctx.retintColor(rgba(219, 230, 245, 0.36f), withAlpha(c1, 0.44f), 0.85f));
                    canvas.drawRoundRect(tmpRect, dp(4.5f), dp(4.5f), strokePaint);
                    // Brass top glint accent
                    strokePaint.setColor(withAlpha(c2, 0.48f));
                    canvas.drawLine(tmpRect.left + dp(8f), tmpRect.top + dp(0.8f), tmpRect.right - dp(8f), tmpRect.top + dp(0.8f), strokePaint);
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

                    // Victorian Row 3 Console Dock
                    tmpRect.set(dp(6f), dTop, w - dp(6f), dBot);
                    fillPaint.setColor(ctx.retintColor(rgba(13, 18, 33, Math.min(0.90f, 0.64f * panelOp)), lerpColor(Color.rgb(12, 16, 26), c2, 0.22f), 0.85f));
                    canvas.drawRoundRect(tmpRect, dp(6f), dp(6f), fillPaint);
                    strokePaint.setStrokeWidth(dp(0.8f));
                    strokePaint.setColor(ctx.retintColor(rgba(219, 230, 245, 0.34f), withAlpha(c1, 0.40f), 0.85f));
                    canvas.drawRoundRect(tmpRect, dp(6f), dp(6f), strokePaint);
                    strokePaint.setColor(withAlpha(c2, 0.50f));
                    canvas.drawLine(tmpRect.left + dp(10f), tmpRect.top + dp(0.75f), tmpRect.right - dp(10f), tmpRect.top + dp(0.75f), strokePaint);
                    float dMid = tmpRect.centerY();
                    fillPaint.setColor(withAlpha(c2, 0.82f));
                    for (float px : new float[]{tmpRect.left + dp(1.5f), tmpRect.right - dp(1.5f)}) {
                        iconPath.reset();
                        iconPath.moveTo(px, dMid - dp(1.5f));
                        iconPath.lineTo(px + dp(1.5f), dMid);
                        iconPath.lineTo(px, dMid + dp(1.5f));
                        iconPath.lineTo(px - dp(1.5f), dMid);
                        iconPath.close();
                        canvas.drawPath(iconPath, fillPaint);
                    }
                }
            } else if (th.bg == AppTheme.BgStyle.VOCALOID_STAGE) {
                // Hatsune Miku Vocaloid Concert Stage architecture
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
                    // Row 1 Vocaloid Display Plaque + glowing "01" LED badge
                    tmpRect.set(pLeft, pTop, w - dp(58f), pBot);
                    fillPaint.setColor(ctx.retintColor(rgba(10, 16, 26, Math.min(0.90f, 0.68f * panelOp)), lerpColor(Color.rgb(10, 14, 24), c1, 0.22f), 0.85f));
                    canvas.drawRoundRect(tmpRect, dp(8f), dp(8f), fillPaint);
                    strokePaint.setStrokeWidth(dp(0.85f));
                    strokePaint.setColor(withAlpha(c1, 0.44f));
                    canvas.drawRoundRect(tmpRect, dp(8f), dp(8f), strokePaint);
                    // Glowing "01" LED badge top-right of Row 1 plaque
                    textPaint.setTypeface(tfBold(th));
                    textPaint.setTextSize(dp(7.8f));
                    textPaint.setTextAlign(Paint.Align.RIGHT);
                    textPaint.setColor(withAlpha(c2, 0.94f));
                    float bRight = tmpRect.right - dp(5f);
                    float bBase = tmpRect.top + dp(10f);
                    canvas.drawText("01", bRight, bBase, textPaint);
                    strokePaint.setStrokeWidth(dp(0.8f));
                    strokePaint.setColor(withAlpha(c1, 0.72f));
                    canvas.drawLine(bRight - dp(10f), bBase + dp(2.2f), bRight, bBase + dp(2.2f), strokePaint);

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

                    // Bottom piano-roll key ticks (magenta + teal)
                    float ky = tmpRect.bottom - dp(2.4f);
                    int ki = 0;
                    for (float kx = tmpRect.left + dp(10f); kx < tmpRect.right - dp(20f); kx += dp(5.2f), ki++) {
                        boolean big = (ki % 3 == 0);
                        fillPaint.setColor(withAlpha(c2, big ? 0.68f : 0.34f));
                        canvas.drawRect(kx, ky, kx + (big ? dp(2.4f) : dp(1.4f)), ky + dp(1.3f), fillPaint);
                    }
                    // Dual status pills bottom-right of dock (magenta + teal)
                    fillPaint.setColor(withAlpha(c2, 0.90f));
                    canvas.drawRoundRect(tmpRect.right - dp(16f), ky - dp(0.2f), tmpRect.right - dp(11.5f), ky + dp(1.5f), dp(0.7f), dp(0.7f), fillPaint);
                    fillPaint.setColor(withAlpha(c1, 0.92f));
                    canvas.drawRoundRect(tmpRect.right - dp(10f), ky - dp(0.2f), tmpRect.right - dp(5.5f), ky + dp(1.5f), dp(0.7f), dp(0.7f), fillPaint);
                }
            } else {
                return false;
            }
        return true;
    }
}
