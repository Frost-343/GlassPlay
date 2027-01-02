package com.frost343.spotifyglass.ui;

import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.LinearGradient;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.RectF;
import android.graphics.Shader;
import android.graphics.Typeface;
import android.text.TextPaint;
import android.text.TextUtils;
import android.view.View;

import com.frost343.spotifyglass.AppPrefs;
import com.frost343.spotifyglass.AppTheme;

/**
 * Live miniature Pill preview inside MainActivity's Hero card.
 * Reflects the active theme (including Miku twin-tails), pill size (Nano..Grande),
 * inline Pill controls, themed mini progress bar, and crystal opacity.
 */
public final class PillPreviewView extends View {
    private final AppPrefs prefs;
    private final float density;
    private final Paint fill = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Paint stroke = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final TextPaint text = new TextPaint(Paint.ANTI_ALIAS_FLAG);
    private final Path tri = new Path();
    private final RectF pillRect = new RectF();
    private final RectF barRect = new RectF();

    private Shader cachedTint;
    private int tintThemeId = -1;
    private float tintLeft = -1f;
    private float tintW = -1f;
    private float tintOp = -1f;

    public PillPreviewView(Context ctx, AppPrefs prefs) {
        super(ctx);
        this.prefs = prefs;
        this.density = ctx.getResources().getDisplayMetrics().density;
        stroke.setStyle(Paint.Style.STROKE);
    }

    private float dp(float v) {
        return v * density;
    }

    @Override
    protected void onDraw(Canvas c) {
        int vw = getWidth();
        int vh = getHeight();
        if (vw <= 0 || vh <= 0) return;

        AppTheme th = AppTheme.of(prefs.themeId);
        float scale = 1.40f;
        float pw = Math.min(vw - dp(18f), dp(prefs.pillWidthDp() * scale));
        float ph = Math.min(vh - dp(14f), dp(prefs.pillHeightDp() * scale));
        float left = (vw - pw) * 0.5f;
        float top = (vh - ph) * 0.5f;
        pillRect.set(left, top, left + pw, top + ph);

        float rad = Math.min(ph * 0.5f, dp(th.pillRadiusDp * 1.15f));

        // Pill base fill matching AppTheme opacity formula (honest down to 10%)
        float alpha = Math.max(th.baseAlphaMin, Math.min(th.baseAlphaMax,
                prefs.opacity * th.baseAlphaScale + th.baseAlphaBias));
        fill.setShader(null);
        fill.setColor(HubUiKit.withAlpha(th.baseRgb, alpha));
        c.drawRoundRect(pillRect, rad, rad, fill);

        // Subtle dual-accent inner tint sheen scaled by opacity (cached)
        float opNorm = Math.max(0f, Math.min(1f, (prefs.opacity - 0.10f) / 0.85f));
        float washScale = 0.28f + 0.82f * opNorm;
        if (cachedTint == null || tintThemeId != th.id
                || Math.abs(left - tintLeft) > 0.5f || Math.abs(pw - tintW) > 0.5f
                || Math.abs(prefs.opacity - tintOp) > 0.005f) {
            tintThemeId = th.id;
            tintLeft = left;
            tintW = pw;
            tintOp = prefs.opacity;
            cachedTint = new LinearGradient(
                    left, top, left + pw, top + ph,
                    HubUiKit.withAlpha(th.accent1, (th.isLight ? 0.14f : 0.16f) * washScale),
                    HubUiKit.withAlpha(th.accent2, (th.isLight ? 0.10f : 0.12f) * washScale),
                    Shader.TileMode.CLAMP);
        }
        fill.setShader(cachedTint);
        c.drawRoundRect(pillRect, rad, rad, fill);
        fill.setShader(null);

        // Crisp Liquid Glass rim border
        stroke.setStrokeWidth(dp(1.25f));
        stroke.setColor(HubUiKit.withAlpha(th.rimMidHi, 0.72f));
        c.drawRoundRect(pillRect, rad, rad, stroke);

        boolean isMiku = (th.art == AppTheme.ArtStyle.TWIN_RIBBON);
        boolean isTeto = (th.art == AppTheme.ArtStyle.TWIN_DRILLS);
        boolean isNeru = (th.art == AppTheme.ArtStyle.SIDE_PONYTAIL);
        boolean isHair = (isMiku || isTeto || isNeru);
        float contentCy = top + ph * 0.5f - dp(1.2f);
        float artD = ph - dp(isTeto ? 13.5f : (isHair ? 12f : 10f));
        float artCx = left + dp(isTeto ? 10.0f : (isHair ? 8.5f : 5.5f)) + artD * 0.5f;

        // Character hair motifs behind emblem (Miku twin-tails, Teto twin-drills, Neru side-ponytail)
        if (isMiku) {
            float reach = artD * 0.20f;
            float drop = artD * 0.86f;
            fill.setColor(HubUiKit.withAlpha(th.accent1, 0.94f));
            for (int side = -1; side <= 1; side += 2) {
                float ax = artCx + side * (artD * 0.42f);
                float ay = contentCy - artD * 0.34f;
                tri.reset();
                tri.moveTo(ax, ay);
                tri.quadTo(ax + side * reach * 1.1f, ay + drop * 0.45f, ax + side * reach * 0.85f, ay + drop);
                tri.quadTo(ax + side * reach * 0.25f, ay + drop * 0.52f, ax, ay + artD * 0.22f);
                tri.close();
                c.drawPath(tri, fill);
            }
        } else if (isTeto) {
            float rx = Math.max(dp(2.6f), artD * 0.16f);
            float dh = artD * 0.78f;
            fill.setColor(HubUiKit.withAlpha(th.accent1, 0.96f));
            for (int side = -1; side <= 1; side += 2) {
                float tx0 = artCx + side * (artD * 0.54f + rx * 0.45f);
                float ty0 = contentCy - artD * 0.34f;
                int sc = c.save();
                c.rotate(side * -12f, tx0, ty0);
                tri.reset();
                tri.moveTo(tx0 - rx, ty0);
                tri.lineTo(tx0 + rx, ty0);
                tri.lineTo(tx0, ty0 + dh);
                tri.close();
                c.drawPath(tri, fill);
                c.restoreToCount(sc);
            }
        } else if (isNeru) {
            float reach = artD * 0.22f;
            float drop = artD * 0.88f;
            float ax = artCx - artD * 0.44f;
            float ay = contentCy - artD * 0.34f;
            fill.setColor(HubUiKit.withAlpha(th.accent1, 0.96f));
            tri.reset();
            tri.moveTo(ax, ay);
            tri.quadTo(ax - reach * 1.2f, ay + drop * 0.45f, ax - reach * 0.75f, ay + drop);
            tri.quadTo(ax - reach * 0.20f, ay + drop * 0.55f, ax, ay + artD * 0.24f);
            tri.close();
            c.drawPath(tri, fill);
        }

        // Miniature GlassPlay artwork emblem on left
        fill.setColor(th.isLight ? Color.argb(60, 0, 0, 0) : Color.argb(38, 255, 255, 255));
        c.drawCircle(artCx, contentCy, artD * 0.5f, fill);
        stroke.setStrokeWidth(dp(1.1f));
        stroke.setColor(HubUiKit.withAlpha(th.accent2, 0.85f));
        c.drawCircle(artCx, contentCy, artD * 0.34f, stroke);

        float tw = artD * 0.15f;
        float tht = artD * 0.18f;
        float ox = artD * 0.03f;
        tri.reset();
        tri.moveTo(artCx - tw * 0.7f + ox, contentCy - tht);
        tri.lineTo(artCx + tw * 1.15f + ox, contentCy);
        tri.lineTo(artCx - tw * 0.7f + ox, contentCy + tht);
        tri.close();
        fill.setColor(HubUiKit.withAlpha(th.accent1, 0.98f));
        c.drawPath(tri, fill);

        // Miku angled magenta hairtie clips
        if (isMiku) {
            float cw = Math.max(dp(3.2f), artD * 0.18f);
            float ch = cw * 1.25f;
            for (int side = -1; side <= 1; side += 2) {
                float cx = artCx + side * (artD * 0.36f);
                float cy = contentCy - artD * 0.34f;
                int sc = c.save();
                c.rotate(side * 34f, cx, cy);
                barRect.set(cx - cw * 0.5f, cy - ch * 0.5f, cx + cw * 0.5f, cy + ch * 0.5f);
                fill.setColor(Color.rgb(16, 18, 24));
                c.drawRoundRect(barRect, dp(0.9f), dp(0.9f), fill);
                stroke.setStrokeWidth(dp(1.0f));
                stroke.setColor(th.accent2);
                c.drawRoundRect(barRect, dp(0.9f), dp(0.9f), stroke);
                c.restoreToCount(sc);
            }
        }

        // Equalizer bars on right
        float eqRight = left + pw - dp(9.5f);
        float[] heights = new float[]{0.40f, 0.78f, 0.56f, 0.88f};
        float barW = dp(2.2f);
        float gap = dp(2.2f);
        float eqW = heights.length * barW + (heights.length - 1) * gap;
        float eqStart = eqRight - eqW;
        float eqMaxH = ph * 0.40f;
        for (int i = 0; i < heights.length; i++) {
            float bh = Math.max(dp(3f), eqMaxH * heights[i]);
            float bx = eqStart + i * (barW + gap);
            barRect.set(bx, contentCy - bh * 0.5f, bx + barW, contentCy + bh * 0.5f);
            fill.setColor(i % 2 == 0 ? th.accent1 : th.accent2);
            c.drawRoundRect(barRect, barW * 0.5f, barW * 0.5f, fill);
        }

        // Inline Play/Pause & Next preview buttons when enabled
        float controlsLeft = eqStart;
        if (prefs.pillControls) {
            float btnD = Math.max(dp(15f), Math.min(dp(22f), ph * 0.54f));
            float btnGap = dp(3.5f);
            float nextCx = eqStart - dp(5f) - btnD * 0.5f;
            float playCx = nextCx - btnD - btnGap;

            // Play/Pause circle
            fill.setColor(HubUiKit.withAlpha(th.accent1, 0.88f));
            c.drawCircle(playCx, contentCy, btnD * 0.5f, fill);
            fill.setColor(Color.rgb(12, 16, 22));
            float pb = btnD * 0.12f;
            float phh = btnD * 0.22f;
            c.drawRect(playCx - pb * 1.4f, contentCy - phh, playCx - pb * 0.4f, contentCy + phh, fill);
            c.drawRect(playCx + pb * 0.4f, contentCy - phh, playCx + pb * 1.4f, contentCy + phh, fill);

            // Next circle
            fill.setColor(HubUiKit.withAlpha(th.surfaceBg, 0.85f));
            c.drawCircle(nextCx, contentCy, btnD * 0.5f, fill);
            stroke.setStrokeWidth(dp(0.85f));
            stroke.setColor(th.surfaceBd);
            c.drawCircle(nextCx, contentCy, btnD * 0.5f, stroke);
            fill.setColor(th.textMain);
            float ns = btnD * 0.20f;
            tri.reset();
            tri.moveTo(nextCx - ns * 0.8f, contentCy - ns * 0.85f);
            tri.lineTo(nextCx + ns * 0.4f, contentCy);
            tri.lineTo(nextCx - ns * 0.8f, contentCy + ns * 0.85f);
            tri.close();
            c.drawPath(tri, fill);
            c.drawRect(nextCx + ns * 0.45f, contentCy - ns * 0.85f, nextCx + ns * 0.9f, contentCy + ns * 0.85f, fill);

            controlsLeft = playCx - btnD * 0.5f;
        }

        // Title & Theme subtitle
        float tx = artCx + artD * 0.5f + dp(isTeto ? 10.5f : (isHair ? 9f : 6.5f));
        float maxTextW = Math.max(dp(16f), controlsLeft - tx - dp(5f));
        text.setTypeface(Typeface.DEFAULT_BOLD);
        text.setTextSize(dp(prefs.pillSize == AppPrefs.SIZE_NANO ? 9.5f : 10.8f));
        text.setColor(th.textMain);
        String titleStr = "GlassPlay";
        if (text.measureText(titleStr) > maxTextW) {
            titleStr = TextUtils.ellipsize(titleStr, text,
                    maxTextW, TextUtils.TruncateAt.END).toString();
        }

        if (prefs.pillSize == AppPrefs.SIZE_NANO) {
            c.drawText(titleStr, tx, contentCy + dp(3.4f), text);
        } else {
            c.drawText(titleStr, tx, contentCy - dp(1.2f), text);
            text.setTypeface(Typeface.DEFAULT);
            text.setTextSize(dp(8.8f));
            text.setColor(th.textSub);
            String subStr = th.label + " · " + prefs.pillSizeLabel();
            if (text.measureText(subStr) > maxTextW) {
                subStr = TextUtils.ellipsize(subStr, text,
                        maxTextW, TextUtils.TruncateAt.END).toString();
            }
            c.drawText(subStr, tx, contentCy + dp(9.0f), text);
        }

        // Themed miniature bottom progress bar preview (62% filled)
        float pBarL = Math.max(left + rad * 0.65f, artCx + artD * 0.5f + dp(isHair ? 7f : 4f));
        float pBarR = left + pw - Math.max(dp(12f), rad * 0.65f);
        if (pBarR > pBarL + dp(12f)) {
            float pBarY = top + ph - dp(3.0f);
            float pBarH = dp(2.0f);
            barRect.set(pBarL, pBarY - pBarH * 0.5f, pBarR, pBarY + pBarH * 0.5f);
            fill.setColor(HubUiKit.withAlpha(th.railBg, 0.55f));
            c.drawRoundRect(barRect, pBarH * 0.5f, pBarH * 0.5f, fill);

            float fw = (pBarR - pBarL) * 0.62f;
            barRect.set(pBarL, pBarY - pBarH * 0.5f, pBarL + fw, pBarY + pBarH * 0.5f);
            fill.setShader(new LinearGradient(pBarL, pBarY, pBarL + fw, pBarY, th.accent1, th.accent2, Shader.TileMode.CLAMP));
            c.drawRoundRect(barRect, pBarH * 0.5f, pBarH * 0.5f, fill);
            fill.setShader(null);
            fill.setColor(isMiku ? th.accent2 : Color.WHITE);
            c.drawCircle(pBarL + fw, pBarY, dp(1.5f), fill);
        }
    }
}
