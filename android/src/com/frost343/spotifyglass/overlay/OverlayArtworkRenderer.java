package com.frost343.spotifyglass.overlay;

import android.graphics.Bitmap;
import android.graphics.BitmapShader;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.LinearGradient;
import android.graphics.Matrix;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.RectF;
import android.graphics.Shader;
import android.graphics.Typeface;
import android.os.SystemClock;
import android.text.TextPaint;

import com.frost343.spotifyglass.AppPrefs;
import com.frost343.spotifyglass.AppTheme;
import com.frost343.spotifyglass.MediaState;

import static com.frost343.spotifyglass.overlay.OverlayDrawUtils.*;

/**
 * Renders album artwork, placeholders, and themed frames across all 19 ArtStyles
 * (including Hatsune Miku twin-tails & hairtie clips in both Pill and Card).
 */
final class OverlayArtworkRenderer {
    private final OverlayRenderContext ctx;
    private final Matrix artMatrix = new Matrix();
    private Bitmap cachedArtBmp;
    private BitmapShader cachedArtShader;

    OverlayArtworkRenderer(OverlayRenderContext ctx) {
        this.ctx = ctx;
    }

    private float dp(float v) { return ctx.dp(v); }
    private int effAccent1(AppTheme th) { return ctx.effAccent1(th); }
    private int effAccent2(AppTheme th) { return ctx.effAccent2(th); }
    private Paint fillPaintWith(int col) { return ctx.fillPaintWith(col); }
    private void drawTri(Canvas c, float x1, float y1, float x2, float y2, float x3, float y3, int col) {
        ctx.drawTri(c, x1, y1, x2, y2, x3, y3, col);
    }
    private Typeface tfRegular(AppTheme th) { return ctx.tfRegular(th); }
    private Typeface tfBold(AppTheme th) { return ctx.tfBold(th); }
    private float textDp(AppTheme th, float v) { return ctx.textDp(th, v); }

    void drawArt(Canvas c, RectF rect, float radius, boolean isCircle, AppTheme th) {
        final Paint fillPaint = ctx.fillPaint;
        final Paint strokePaint = ctx.strokePaint;
        final Paint artPaint = ctx.artPaint;
        final TextPaint textPaint = ctx.textPaint;
        final Path iconPath = ctx.iconPath;
        final RectF tmpRect = ctx.tmpRect;
        final MediaState media = ctx.media;
        final AppPrefs prefs = ctx.prefs;
        final long animStartMs = ctx.animStartMs;

        // Character hair motifs drawn BEHIND artwork (visible in all 4 Pill sizes and Card)
        if (th.art == AppTheme.ArtStyle.TWIN_RIBBON) {
            drawMikuTwintails(c, rect, th);
        } else if (th.art == AppTheme.ArtStyle.TWIN_DRILLS) {
            drawTetoTwinDrills(c, rect, th);
        } else if (th.art == AppTheme.ArtStyle.SIDE_PONYTAIL) {
            drawNeruSidePonytail(c, rect, th);
        }

        // Zero-stencil GPU artwork drawing via cached BitmapShader + Matrix (eliminates Mali clipPath StencilAttachment)
        if (media.artwork != null && !media.artwork.isRecycled()) {
            if (cachedArtBmp != media.artwork || cachedArtShader == null) {
                cachedArtBmp = media.artwork;
                cachedArtShader = new BitmapShader(media.artwork, Shader.TileMode.CLAMP, Shader.TileMode.CLAMP);
            }
            float bw = Math.max(1f, media.artwork.getWidth());
            float bh = Math.max(1f, media.artwork.getHeight());
            artMatrix.reset();
            artMatrix.setScale(rect.width() / bw, rect.height() / bh);
            artMatrix.postTranslate(rect.left, rect.top);
            if (isCircle && media.playing) {
                float angle = (float) (((SystemClock.elapsedRealtime() - animStartMs) * 0.022) % 360.0);
                artMatrix.postRotate(angle, rect.centerX(), rect.centerY());
            }
            cachedArtShader.setLocalMatrix(artMatrix);
            artPaint.setShader(cachedArtShader);
            if (isCircle) {
                c.drawOval(rect, artPaint);
            } else if (radius > 0.25f) {
                c.drawRoundRect(rect, radius, radius, artPaint);
            } else {
                c.drawRect(rect, artPaint);
            }
            artPaint.setShader(null);
        } else {
            cachedArtBmp = null;
            cachedArtShader = null;
            fillPaint.setShader(null);
            fillPaint.setColor(rgba(255, 255, 255, 0.14f));
            if (isCircle) {
                c.drawOval(rect, fillPaint);
            } else if (radius > 0.25f) {
                c.drawRoundRect(rect, radius, radius, fillPaint);
            } else {
                c.drawRect(rect, fillPaint);
            }
            float cx = rect.centerX();
            float cy = rect.centerY();
            float s = rect.width() / 24f;
            strokePaint.setShader(null);
            strokePaint.setColor(withAlpha(effAccent2(th), 0.78f));
            strokePaint.setStrokeWidth(Math.max(dp(0.8f), 1.15f * s));
            c.drawCircle(cx, cy, rect.width() * 0.34f, strokePaint);
            float tw = rect.width() * 0.16f;
            float thTri = rect.height() * 0.19f;
            float ox = rect.width() * 0.03f;
            iconPath.reset();
            iconPath.moveTo(cx - tw * 0.72f + ox, cy - thTri);
            iconPath.lineTo(cx + tw * 1.15f + ox, cy);
            iconPath.lineTo(cx - tw * 0.72f + ox, cy + thTri);
            iconPath.close();
            fillPaint.setColor(withAlpha(effAccent1(th), 0.96f));
            c.drawPath(iconPath, fillPaint);
        }
        if (th.art == AppTheme.ArtStyle.AERO_JEWEL) {
            fillPaint.setShader(null);
            fillPaint.setColor(rgba(255, 255, 255, 0.20f));
            float inset = isCircle ? rect.width() * 0.14f : dp(1.2f);
            tmpRect.set(rect.left + inset, rect.top + dp(0.8f), rect.right - inset, rect.top + rect.height() * 0.44f);
            if (isCircle) c.drawOval(tmpRect, fillPaint);
            else c.drawRoundRect(tmpRect, Math.max(0f, radius - dp(1f)), Math.max(0f, radius - dp(1f)), fillPaint);
        } else if (th.art == AppTheme.ArtStyle.SQUIRCLE || th.art == AppTheme.ArtStyle.CIRCLE) {
            // Delicate top Liquid Glass specular sheen without GPU clipPath
            fillPaint.setShader(null);
            fillPaint.setColor(rgba(255, 255, 255, th.isLight ? 0.24f : 0.14f));
            float inset = isCircle ? rect.width() * 0.18f : dp(1.6f);
            tmpRect.set(rect.left + inset, rect.top + dp(0.8f), rect.right - inset, rect.top + rect.height() * 0.30f);
            if (isCircle) c.drawOval(tmpRect, fillPaint);
            else c.drawRoundRect(tmpRect, Math.max(0f, radius - dp(1.4f)), Math.max(0f, radius - dp(1.4f)), fillPaint);
        }

        // Thin white concentric inner disc ring for YouTube Music spinning disc
        if (th.art == AppTheme.ArtStyle.YT_DISC && isCircle) {
            strokePaint.setShader(null);
            strokePaint.setStrokeWidth(dp(0.95f));
            strokePaint.setColor(rgba(255, 255, 255, 0.55f));
            c.drawCircle(rect.centerX(), rect.centerY(), rect.width() * 0.34f, strokePaint);
        }

        // Vinyl / Cassette Reel hub in Pill & Card mode
        if ((th.art == AppTheme.ArtStyle.VINYL || th.art == AppTheme.ArtStyle.CASSETTE_REEL) && isCircle) {
            float cx = rect.centerX();
            float cy = rect.centerY();
            strokePaint.setShader(null);
            strokePaint.setStrokeWidth(dp(0.75f));
            strokePaint.setColor(rgba(0, 0, 0, 0.36f));
            c.drawCircle(cx, cy, rect.width() * 0.38f, strokePaint);
            if (th.art == AppTheme.ArtStyle.VINYL) {
                strokePaint.setColor(rgba(255, 255, 255, 0.14f));
                c.drawCircle(cx, cy, rect.width() * 0.27f, strokePaint);
                double sheenA = media.playing ? ((SystemClock.elapsedRealtime() - animStartMs) * 0.0016) : -0.75;
                strokePaint.setStrokeWidth(dp(1.2f));
                strokePaint.setColor(rgba(255, 255, 255, 0.20f));
                c.drawLine(
                        cx + (float) Math.cos(sheenA) * (rect.width() * 0.16f),
                        cy + (float) Math.sin(sheenA) * (rect.height() * 0.16f),
                        cx + (float) Math.cos(sheenA) * (rect.width() * 0.42f),
                        cy + (float) Math.sin(sheenA) * (rect.height() * 0.42f),
                        strokePaint
                );
            }
            fillPaint.setShader(null);
            fillPaint.setColor(rgba(16, 12, 8, 0.92f));
            c.drawCircle(cx, cy, dp(2.4f), fillPaint);
            strokePaint.setStrokeWidth(dp(0.95f));
            strokePaint.setColor(th.art == AppTheme.ArtStyle.VINYL
                    ? withAlpha(effAccent1(th), 0.85f)
                    : rgba(242, 204, 132, 0.65f));
            c.drawCircle(cx, cy, dp(2.4f), strokePaint);
            if (th.art == AppTheme.ArtStyle.CASSETTE_REEL) {
                double baseA = media.playing ? ((SystemClock.elapsedRealtime() - animStartMs) * 0.0022) : 0.0;
                strokePaint.setStrokeWidth(dp(0.9f));
                for (int i = 0; i < 3; i++) {
                    double a = baseA + i * (2.0 * Math.PI / 3.0);
                    c.drawLine(
                            cx + (float) Math.cos(a) * dp(2.4f),
                            cy + (float) Math.sin(a) * dp(2.4f),
                            cx + (float) Math.cos(a) * (rect.width() * 0.28f),
                            cy + (float) Math.sin(a) * (rect.height() * 0.28f),
                            strokePaint
                    );
                }
            }
        }

        strokePaint.setShader(null);
        int bCol;
        float bW = dp(0.9f);
        switch (th.art) {
            case NEON_FRAME:
                bCol = withAlpha(effAccent1(th), 0.92f);
                bW = dp(1.25f);
                break;
            case HYPER_SQUIRCLE:
                bCol = withAlpha(effAccent1(th), 0.72f);
                bW = dp(1.1f);
                break;
            case CASSETTE_REEL:
                bCol = rgba(224, 173, 92, 0.84f);
                bW = dp(1.2f);
                break;
            case AERO_JEWEL:
                bCol = rgba(235, 250, 255, 0.86f);
                bW = dp(1.2f);
                break;
            case WA_AVATAR:
                bCol = withAlpha(effAccent1(th), 0.72f);
                bW = dp(1.1f);
                break;
            case YT_DISC:
                bCol = withAlpha(effAccent1(th), 0.78f);
                bW = dp(1.1f);
                break;
            case POCKET_WATCH:
                bCol = withAlpha(effAccent2(th), 0.84f);
                bW = dp(1.15f);
                break;
            case ZZZ_TAPE:
                bCol = withAlpha(effAccent1(th), 0.90f);
                bW = dp(1.25f);
                break;
            case STELLAR_ORB:
                bCol = withAlpha(effAccent1(th), 0.82f);
                bW = dp(1.1f);
                break;
            case DISCORD_AVATAR:
                bCol = media.playing ? withAlpha(effAccent2(th), 0.88f) : rgba(255, 255, 255, 0.25f);
                bW = dp(media.playing ? 1.35f : 0.95f);
                break;
            case ITEM_SLOT:
                bCol = rgba(133, 148, 143, 0.90f);
                bW = dp(1.2f);
                break;
            case TAC_RETICLE:
                bCol = withAlpha(effAccent1(th), 0.76f);
                bW = dp(1.1f);
                break;
            case CRYSTAL_PORTRAIT:
                bCol = rgba(255, 255, 255, 0.92f);
                bW = dp(1.3f);
                break;
            case HERO_FRAME:
                bCol = withAlpha(effAccent1(th), 0.92f);
                bW = dp(1.4f);
                break;
            case TWIN_RIBBON:
                bCol = withAlpha(effAccent1(th), 0.92f);
                bW = dp(1.25f);
                break;
            case CIRCLE:
                bCol = rgba(255, 255, 255, 0.82f);
                bW = dp(1.2f);
                break;
            case VINYL:
                bCol = withAlpha(effAccent1(th), 0.65f);
                bW = dp(1.05f);
                break;
            default:
                bCol = th.isLight ? rgba(255, 255, 255, 0.72f) : rgba(255, 255, 255, 0.42f);
                break;
        }
        strokePaint.setStrokeWidth(bW);
        strokePaint.setColor(bCol);
        if (isCircle) {
            c.drawOval(rect, strokePaint);
        } else if (radius > 0.25f) {
            c.drawRoundRect(rect, radius, radius, strokePaint);
        } else {
            c.drawRect(rect, strokePaint);
        }

        // Signature WhatsApp / Discord green online badge dot at bottom-right of avatar
        if ((th.art == AppTheme.ArtStyle.WA_AVATAR || th.art == AppTheme.ArtStyle.DISCORD_AVATAR) && rect.width() >= dp(20f)) {
            float r = rect.width() * 0.5f;
            float bx = rect.right - r * 0.22f;
            float by = rect.bottom - r * 0.22f;
            float dotR = Math.max(dp(2.6f), Math.min(dp(4.8f), rect.width() * 0.12f));
            fillPaint.setShader(null);
            fillPaint.setColor(th.art == AppTheme.ArtStyle.DISCORD_AVATAR ? effAccent2(th) : effAccent1(th));
            c.drawCircle(bx, by, dotR, fillPaint);
            strokePaint.setStrokeWidth(dp(1.2f));
            strokePaint.setColor(th.art == AppTheme.ArtStyle.DISCORD_AVATAR ? Color.rgb(43, 45, 49) : Color.rgb(11, 20, 26));
            c.drawCircle(bx, by, dotR, strokePaint);
        }
        // Extra theme-specific artwork overlays
        if (th.art == AppTheme.ArtStyle.POCKET_WATCH && isCircle) {
            float cx = rect.centerX();
            float cy = rect.centerY();
            int c2 = effAccent2(th);
            strokePaint.setShader(null);
            strokePaint.setStrokeWidth(dp(0.8f));
            strokePaint.setColor(withAlpha(c2, 0.78f));
            c.drawCircle(cx, cy, rect.width() * 0.42f, strokePaint);
            fillPaint.setShader(null);
            fillPaint.setColor(rgba(224, 235, 250, 0.80f));
            for (int i = 0; i < 12; i++) {
                double a = i * (2.0 * Math.PI / 12.0);
                if (i % 3 == 0) {
                    float r0 = rect.width() * 0.35f;
                    float r1 = rect.width() * 0.46f;
                    c.drawLine(cx + (float) Math.cos(a) * r0, cy + (float) Math.sin(a) * r0,
                            cx + (float) Math.cos(a) * r1, cy + (float) Math.sin(a) * r1, strokePaint);
                } else {
                    float rd = rect.width() * 0.415f;
                    c.drawCircle(cx + (float) Math.cos(a) * rd, cy + (float) Math.sin(a) * rd, dp(0.65f), fillPaint);
                }
            }
            if (rect.width() >= dp(32f)) {
                fillPaint.setColor(withAlpha(c2, 0.85f));
                c.drawRect(cx - dp(1.6f), rect.top - dp(2.8f), cx + dp(1.6f), rect.top + dp(0.2f), fillPaint);
                tmpRect.set(cx - dp(2.5f), rect.top - dp(5.4f), cx + dp(2.5f), rect.top - dp(2.4f));
                c.drawOval(tmpRect, strokePaint);
                // Delicate animated brass pocket-watch second hand
                double secA = media.playing
                        ? ((SystemClock.elapsedRealtime() - animStartMs) * 0.0018 - Math.PI * 0.5)
                        : (-Math.PI * 0.25);
                float hr = rect.width() * 0.32f;
                strokePaint.setStrokeWidth(dp(0.85f));
                strokePaint.setColor(withAlpha(c2, 0.92f));
                c.drawLine(cx, cy, cx + (float) Math.cos(secA) * hr, cy + (float) Math.sin(secA) * hr, strokePaint);
                fillPaint.setColor(withAlpha(c2, 0.98f));
                c.drawCircle(cx, cy, dp(1.3f), fillPaint);
            }
        } else if (th.art == AppTheme.ArtStyle.ZZZ_TAPE) {
            int c1 = effAccent1(th);
            int c2 = effAccent2(th);
            if (isCircle) {
                float cx = rect.centerX();
                float cy = rect.centerY();
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.95f));
                strokePaint.setColor(rgba(0, 0, 0, 0.44f));
                c.drawCircle(cx, cy, rect.width() * 0.36f, strokePaint);
                double baseA = media.playing ? ((SystemClock.elapsedRealtime() - animStartMs) * 0.0022) : 0.0;
                // Subtle outer notched kinetic Drive-Disc ring
                float rOut = rect.width() * 0.47f;
                strokePaint.setColor(withAlpha(c1, 0.55f));
                strokePaint.setStrokeWidth(dp(0.9f));
                for (int i = 0; i < 8; i++) {
                    double a = baseA * 0.5 + i * (2.0 * Math.PI / 8.0);
                    c.drawLine(cx + (float) Math.cos(a) * (rOut - dp(1.6f)), cy + (float) Math.sin(a) * (rOut - dp(1.6f)),
                            cx + (float) Math.cos(a) * rOut, cy + (float) Math.sin(a) * rOut, strokePaint);
                }
                strokePaint.setColor(withAlpha(c2, 0.95f));
                strokePaint.setStrokeWidth(dp(1.45f));
                for (int i = 0; i < 3; i++) {
                    double a = baseA + i * (2.0 * Math.PI / 3.0);
                    c.drawLine(cx + (float) Math.cos(a) * dp(3.4f), cy + (float) Math.sin(a) * dp(3.4f),
                            cx + (float) Math.cos(a) * (rect.width() * 0.34f), cy + (float) Math.sin(a) * (rect.height() * 0.34f), strokePaint);
                }
                strokePaint.setStrokeWidth(dp(1.35f));
                strokePaint.setColor(withAlpha(c1, 0.95f));
                c.drawCircle(cx, cy, dp(3.3f), strokePaint);
                fillPaint.setShader(null);
                fillPaint.setColor(rgba(15, 15, 18, 0.96f));
                c.drawCircle(cx, cy, dp(1.4f), fillPaint);
            } else {
                // Jet-black comic hard-shadow along right & bottom edges
                fillPaint.setShader(null);
                fillPaint.setColor(rgba(0, 0, 0, 0.80f));
                float sh = dp(1.7f);
                c.drawRect(rect.right, rect.top + sh, rect.right + sh, rect.bottom + sh, fillPaint);
                c.drawRect(rect.left + sh, rect.bottom, rect.right + sh, rect.bottom + sh, fillPaint);
                // Bold orange L-brackets with dark shadow
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(1.5f));
                strokePaint.setColor(withAlpha(c2, 0.96f));
                float tk = dp(5.2f);
                c.drawLine(rect.left, rect.top, rect.left + tk, rect.top, strokePaint);
                c.drawLine(rect.left, rect.top, rect.left, rect.top + tk, strokePaint);
                c.drawLine(rect.right, rect.bottom, rect.right - tk, rect.bottom, strokePaint);
                c.drawLine(rect.right, rect.bottom, rect.right, rect.bottom - tk, strokePaint);
                // Random Play VHS spine tab (two horizontal micro-stripes in c1 & c2 along top-right)
                fillPaint.setColor(withAlpha(c1, 0.95f));
                c.drawRect(rect.right - dp(8.2f), rect.top + dp(2.0f), rect.right - dp(2.0f), rect.top + dp(3.5f), fillPaint);
                fillPaint.setColor(withAlpha(c2, 0.95f));
                c.drawRect(rect.right - dp(6.0f), rect.top + dp(4.3f), rect.right - dp(2.0f), rect.top + dp(5.6f), fillPaint);
            }
        } else if (th.art == AppTheme.ArtStyle.STELLAR_ORB) {
            int c2 = effAccent2(th);
            if (isCircle) {
                float cx = rect.centerX();
                float cy = rect.centerY();
                float or = rect.width() * 0.39f;
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.85f));
                strokePaint.setColor(withAlpha(c2, 0.62f));
                c.drawCircle(cx, cy, or, strokePaint);
                double baseA = media.playing ? ((SystemClock.elapsedRealtime() - animStartMs) * 0.0018) : 0.0;
                fillPaint.setShader(null);
                fillPaint.setColor(withAlpha(effAccent1(th), 0.96f));
                for (int i = 0; i < 2; i++) {
                    double a = baseA + i * Math.PI;
                    c.drawCircle(cx + (float) Math.cos(a) * or, cy + (float) Math.sin(a) * or, dp(1.15f), fillPaint);
                }
            } else {
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.85f));
                strokePaint.setColor(withAlpha(c2, 0.68f));
                float tk = dp(3.4f);
                c.drawLine(rect.left + dp(2f), rect.top + dp(2f), rect.left + dp(2f) + tk, rect.top + dp(2f), strokePaint);
                c.drawLine(rect.left + dp(2f), rect.top + dp(2f), rect.left + dp(2f), rect.top + dp(2f) + tk, strokePaint);
                c.drawLine(rect.right - dp(2f), rect.bottom - dp(2f), rect.right - dp(2f) - tk, rect.bottom - dp(2f), strokePaint);
                c.drawLine(rect.right - dp(2f), rect.bottom - dp(2f), rect.right - dp(2f), rect.bottom - dp(2f) - tk, strokePaint);
                float sx = rect.right - dp(1.6f), sy = rect.top + dp(1.6f), sl = dp(3.5f), tw = dp(0.85f);
                fillPaint.setShader(null);
                fillPaint.setColor(withAlpha(effAccent1(th), 0.96f));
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
                c.drawPath(iconPath, fillPaint);
                fillPaint.setColor(rgba(255, 252, 240, 1f));
                c.drawCircle(sx, sy, dp(0.85f), fillPaint);
            }
        } else if (th.art == AppTheme.ArtStyle.ITEM_SLOT) {
            strokePaint.setShader(null);
            strokePaint.setStrokeWidth(dp(0.95f));
            strokePaint.setColor(rgba(26, 31, 36, 0.88f));
            c.drawLine(rect.left + dp(0.9f), rect.top + dp(0.9f), rect.right - dp(0.9f), rect.top + dp(0.9f), strokePaint);
            c.drawLine(rect.left + dp(0.9f), rect.top + dp(0.9f), rect.left + dp(0.9f), rect.bottom - dp(0.9f), strokePaint);
            strokePaint.setColor(rgba(194, 209, 204, 0.68f));
            c.drawLine(rect.left + dp(0.9f), rect.bottom - dp(0.9f), rect.right - dp(0.9f), rect.bottom - dp(0.9f), strokePaint);
            c.drawLine(rect.right - dp(0.9f), rect.top + dp(0.9f), rect.right - dp(0.9f), rect.bottom - dp(0.9f), strokePaint);
            // Active/selected hotbar refined silver-sage border + dark outer pixel outline
            strokePaint.setStrokeWidth(dp(1.5f));
            strokePaint.setColor(rgba(209, 219, 214, 0.90f));
            c.drawRect(rect.left - dp(0.8f), rect.top - dp(0.8f), rect.right + dp(0.8f), rect.bottom + dp(0.8f), strokePaint);
            strokePaint.setStrokeWidth(dp(0.9f));
            strokePaint.setColor(rgba(10, 13, 15, 0.88f));
            c.drawRect(rect.left - dp(1.6f), rect.top - dp(1.6f), rect.right + dp(1.6f), rect.bottom + dp(1.6f), strokePaint);
        } else if (th.art == AppTheme.ArtStyle.TAC_RETICLE) {
            strokePaint.setShader(null);
            strokePaint.setStrokeWidth(dp(1.05f));
            strokePaint.setColor(withAlpha(effAccent1(th), 0.80f));
            if (isCircle) {
                float cx = rect.centerX();
                float cy = rect.centerY();
                float rr = rect.width() * 0.42f;
                c.drawLine(cx - rr, cy, cx - rr * 0.52f, cy, strokePaint);
                c.drawLine(cx + rr * 0.52f, cy, cx + rr, cy, strokePaint);
                c.drawLine(cx, cy - rr, cx, cy - rr * 0.52f, strokePaint);
                c.drawLine(cx, cy + rr * 0.52f, cx, cy + rr, strokePaint);
            } else {
                float tk = dp(4f);
                c.drawLine(rect.left, rect.top, rect.left + tk, rect.top, strokePaint);
                c.drawLine(rect.left, rect.top, rect.left, rect.top + tk, strokePaint);
                c.drawLine(rect.right, rect.top, rect.right - tk, rect.top, strokePaint);
                c.drawLine(rect.right, rect.top, rect.right, rect.top + tk, strokePaint);
                c.drawLine(rect.left, rect.bottom, rect.left + tk, rect.bottom, strokePaint);
                c.drawLine(rect.left, rect.bottom, rect.left, rect.bottom - tk, strokePaint);
                c.drawLine(rect.right, rect.bottom, rect.right - tk, rect.bottom, strokePaint);
                c.drawLine(rect.right, rect.bottom, rect.right, rect.bottom - tk, strokePaint);
            }
        } else if (th.art == AppTheme.ArtStyle.CRYSTAL_PORTRAIT) {
            float dx = rect.right - dp(2.5f), dy = rect.top + dp(2.5f);
            float dh = isCircle ? dp(3.6f) : dp(5.0f), dw = dh * 0.56f;
            int gHi = ctx.retintColor(rgba(97, 245, 102, 0.98f), withAlpha(effAccent1(th), 0.98f), 0.90f);
            int gLo = ctx.retintColor(rgba(20, 158, 51, 0.98f), withAlpha(effAccent2(th), 0.98f), 0.90f);
            drawTri(c, dx, dy - dh, dx - dw, dy, dx, dy + dh, gHi);
            drawTri(c, dx, dy - dh, dx, dy + dh, dx + dw, dy, gLo);
            strokePaint.setShader(null);
            strokePaint.setStrokeWidth(dp(0.8f));
            strokePaint.setColor(rgba(255, 255, 255, 0.88f));
            c.drawLine(dx, dy - dh, dx - dw, dy, strokePaint);
        } else if (th.art == AppTheme.ArtStyle.TWIN_RIBBON) {
            drawMikuClipsAndHeadset(c, rect, isCircle, th);
        } else if (th.art == AppTheme.ArtStyle.HERO_FRAME) {
            int c1 = effAccent1(th);
            int c2 = effAccent2(th);
            if (media.playing) {
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.85f));
                strokePaint.setColor(withAlpha(c2, 0.48f));
                if (isCircle) {
                    c.drawCircle(rect.centerX(), rect.centerY(), rect.width() * 0.5f + dp(1.2f), strokePaint);
                } else {
                    tmpRect.set(rect.left - dp(1.2f), rect.top - dp(1.2f), rect.right + dp(1.2f), rect.bottom + dp(1.2f));
                    c.drawRoundRect(tmpRect, dp(6.4f), dp(6.4f), strokePaint);
                }
            }
            float cx = rect.centerX();
            int gold = withAlpha(c1, 0.96f);
            int cyan = withAlpha(c2, 0.98f);
            if (isCircle) {
                float ty = rect.top + dp(0.7f);
                drawTri(c, cx - dp(2.7f), ty + dp(1.3f), cx, ty - dp(1.9f), cx + dp(2.7f), ty + dp(1.3f), gold);
                fillPaint.setColor(cyan);
                c.drawCircle(cx, ty + dp(0.4f), dp(0.75f), fillPaint);
            } else {
                float sd = dp(1.7f);
                float[][] pts = new float[][]{
                        {rect.left + dp(0.6f), rect.top + dp(0.6f)},
                        {rect.right - dp(0.6f), rect.top + dp(0.6f)},
                        {rect.left + dp(0.6f), rect.bottom - dp(0.6f)},
                        {rect.right - dp(0.6f), rect.bottom - dp(0.6f)}
                };
                for (float[] p : pts) {
                    drawTri(c, p[0], p[1] - sd, p[0] - sd, p[1], p[0], p[1] + sd, gold);
                    drawTri(c, p[0], p[1] - sd, p[0], p[1] + sd, p[0] + sd, p[1], gold);
                }
                float ty = rect.top;
                drawTri(c, cx - dp(4.5f), ty + dp(1.2f), cx - dp(1.5f), ty - dp(2.8f), cx, ty + dp(0.6f), gold);
                drawTri(c, cx, ty + dp(0.6f), cx + dp(1.5f), ty - dp(2.8f), cx + dp(4.5f), ty + dp(1.2f), gold);
                drawTri(c, cx, ty - dp(3.2f), cx - dp(1.6f), ty - dp(0.4f), cx, ty + dp(1.9f), cyan);
                drawTri(c, cx, ty - dp(3.2f), cx, ty + dp(1.9f), cx + dp(1.6f), ty - dp(0.4f), cyan);
                // Emerald-Green Ultimate-Ready dot at top-right corner
                float ux = rect.right - dp(2.6f), uy = rect.top + dp(2.6f);
                fillPaint.setColor(gold);
                c.drawCircle(ux, uy, dp(2.5f), fillPaint);
                fillPaint.setColor(rgba(46, 232, 108, 0.99f));
                c.drawCircle(ux, uy, dp(1.7f), fillPaint);
                // Lv. 15 beveled gold Hero Shield badge at bottom-right corner
                float lx = rect.right - dp(3.2f), ly = rect.bottom - dp(3.2f);
                float ld = dp(3.4f);
                int dark = rgba(13, 20, 46, 0.96f);
                drawTri(c, lx, ly - ld, lx - ld * 0.88f, ly, lx, ly + ld, dark);
                drawTri(c, lx, ly - ld, lx, ly + ld, lx + ld * 0.88f, ly, dark);
                float ldi = dp(1.9f);
                drawTri(c, lx, ly - ldi, lx - ldi * 0.8f, ly, lx, ly + ldi, gold);
                drawTri(c, lx, ly - ldi, lx, ly + ldi, lx + ldi * 0.8f, ly, gold);
                // Mini crimson-gold dual underline along bottom edge of portrait
                float bw = Math.max(dp(10f), rect.width() - dp(10.5f));
                float bx = rect.left + dp(3.5f), by = rect.bottom - dp(4.2f);
                fillPaint.setColor(cyan);
                tmpRect.set(bx, by, bx + bw, by + dp(1.45f));
                c.drawRoundRect(tmpRect, dp(0.7f), dp(0.7f), fillPaint);
                fillPaint.setColor(gold);
                tmpRect.set(bx, by + dp(1.8f), bx + bw * 0.80f, by + dp(2.8f));
                c.drawRoundRect(tmpRect, dp(0.5f), dp(0.5f), fillPaint);
            }
        } else if (th.art == AppTheme.ArtStyle.TWIN_DRILLS) {
            drawTetoAhogeAndHeadphones(c, rect, isCircle, th);
        } else if (th.art == AppTheme.ArtStyle.SIDE_PONYTAIL) {
            drawNeruClipAndLed(c, rect, isCircle, th);
        } else if (th.art == AppTheme.ArtStyle.YAMATO_SLASH) {
            drawYamatoSlashFrame(c, rect, radius, isCircle, th);
        } else if (th.art == AppTheme.ArtStyle.DEVIL_CREST) {
            drawDevilCrestFrame(c, rect, radius, isCircle, th);
        }
    }

    /**
     * Draws Hatsune Miku's iconic slender 3-strand turquoise twin-tails behind the cover art.
     * Scales cleanly for both Pill (all 4 sizes) and Card without colliding with plaque or edges.
     */
    private void drawMikuTwintails(Canvas c, RectF rect, AppTheme th) {
        final Paint fillPaint = ctx.fillPaint;
        final Paint strokePaint = ctx.strokePaint;
        final Path wavePath = ctx.wavePath;
        final float w = rect.width();
        final boolean isCard = w >= dp(30f);
        final int c1 = effAccent1(th);
        final int deepTeal = lerpColor(c1, Color.rgb(12, 54, 62), 0.48f);
        final int brightAqua = lerpColor(c1, Color.rgb(218, 255, 252), 0.42f);

        float tSec = ctx.media.playing ? ((SystemClock.elapsedRealtime() - ctx.animStartMs) * 0.001f) : 0f;
        float sway = ctx.media.playing ? ((float) Math.sin(tSec * 2.4f) * (isCard ? dp(1.25f) : dp(0.55f))) : 0f;

        // Lateral reach & drop bounded so twin-tails never clip left edge or touch Row 1 plaque / progress bar
        float reach = isCard ? dp(5.8f) : Math.max(dp(2.6f), w * 0.16f);
        float drop = isCard ? (w * 0.96f) : (w * 0.82f);

        fillPaint.setShader(null);
        strokePaint.setShader(null);

        for (int side = -1; side <= 1; side += 2) {
            float anchorX = (side < 0) ? (rect.left + w * 0.08f) : (rect.right - w * 0.08f);
            float anchorY = rect.top + w * 0.14f;
            float s = side;
            float sw = sway * (side < 0 ? 1f : -0.85f);

            // Outer shaded ribbon silhouette (3-strand tapered curve)
            wavePath.reset();
            wavePath.moveTo(anchorX, anchorY);
            wavePath.cubicTo(
                    anchorX + s * (reach * 0.85f), anchorY + drop * 0.22f,
                    anchorX + s * (reach * 1.10f) + sw, anchorY + drop * 0.62f,
                    anchorX + s * (reach * 0.92f) + sw * 1.25f, anchorY + drop
            );
            wavePath.cubicTo(
                    anchorX + s * (reach * 0.48f) + sw * 0.7f, anchorY + drop * 0.72f,
                    anchorX + s * (reach * 0.24f), anchorY + drop * 0.36f,
                    anchorX - s * dp(0.4f), anchorY + w * 0.18f
            );
            wavePath.close();
            fillPaint.setColor(withAlpha(deepTeal, 0.90f));
            c.drawPath(wavePath, fillPaint);

            // Main vibrant turquoise core strand
            wavePath.reset();
            wavePath.moveTo(anchorX, anchorY + dp(0.4f));
            wavePath.cubicTo(
                    anchorX + s * (reach * 0.72f), anchorY + drop * 0.24f,
                    anchorX + s * (reach * 0.94f) + sw * 0.9f, anchorY + drop * 0.60f,
                    anchorX + s * (reach * 0.74f) + sw * 1.15f, anchorY + drop * 0.94f
            );
            wavePath.cubicTo(
                    anchorX + s * (reach * 0.40f) + sw * 0.5f, anchorY + drop * 0.68f,
                    anchorX + s * (reach * 0.18f), anchorY + drop * 0.34f,
                    anchorX - s * dp(0.2f), anchorY + w * 0.14f
            );
            wavePath.close();
            fillPaint.setColor(withAlpha(c1, 0.96f));
            c.drawPath(wavePath, fillPaint);

            // Slender secondary wispy tip + bright aqua specular highlight streak
            strokePaint.setStrokeWidth(isCard ? dp(0.95f) : dp(0.65f));
            strokePaint.setColor(withAlpha(brightAqua, 0.88f));
            wavePath.reset();
            wavePath.moveTo(anchorX + s * (reach * 0.15f), anchorY + dp(1.2f));
            wavePath.quadTo(
                    anchorX + s * (reach * 0.70f) + sw * 0.5f, anchorY + drop * 0.46f,
                    anchorX + s * (reach * 0.56f) + sw, anchorY + drop * 0.86f
            );
            c.drawPath(wavePath, strokePaint);
        }
    }

    /**
     * Draws Hatsune Miku's angled open-slot black-and-magenta hairtie clips (+-34 deg)
     * and subtle headset arc on top of the cover art.
     */
    private void drawMikuClipsAndHeadset(Canvas c, RectF rect, boolean isCircle, AppTheme th) {
        final Paint fillPaint = ctx.fillPaint;
        final Paint strokePaint = ctx.strokePaint;
        final RectF tmpRect = ctx.tmpRect;
        final float w = rect.width();
        final boolean isCard = w >= dp(30f);
        final int c1 = effAccent1(th);
        final int c2 = effAccent2(th);

        fillPaint.setShader(null);
        strokePaint.setShader(null);

        // Subtle dark/teal headset arc across top of cover in Card mode
        if (isCard) {
            strokePaint.setStrokeWidth(dp(1.2f));
            strokePaint.setColor(rgba(16, 22, 32, 0.86f));
            tmpRect.set(rect.left + dp(4f), rect.top - dp(2.2f), rect.right - dp(4f), rect.top + dp(9f));
            c.drawArc(tmpRect, 200f, 140f, false, strokePaint);
            strokePaint.setStrokeWidth(dp(0.65f));
            strokePaint.setColor(withAlpha(c1, 0.72f));
            c.drawArc(tmpRect, 208f, 124f, false, strokePaint);
        }

        // Angled open-slot black-and-magenta hairtie clips (+-34 deg) at top-left & top-right
        float clipW = isCard ? dp(5.2f) : Math.max(dp(2.6f), w * 0.16f);
        float clipH = isCard ? dp(6.4f) : Math.max(dp(3.2f), w * 0.20f);
        float clipR = isCard ? dp(1.2f) : dp(0.7f);
        for (int side = -1; side <= 1; side += 2) {
            float cx = (side < 0)
                    ? (rect.left + (isCircle ? w * 0.15f : dp(1.5f)))
                    : (rect.right - (isCircle ? w * 0.15f : dp(1.5f)));
            float cy = rect.top + (isCircle ? w * 0.16f : dp(2.2f));
            float deg = side * 34f;
            int sc = c.save();
            c.rotate(deg, cx, cy);
            tmpRect.set(cx - clipW * 0.5f, cy - clipH * 0.5f, cx + clipW * 0.5f, cy + clipH * 0.5f);
            fillPaint.setColor(rgba(14, 16, 22, 0.96f));
            c.drawRoundRect(tmpRect, clipR, clipR, fillPaint);
            strokePaint.setStrokeWidth(isCard ? dp(1.15f) : dp(0.85f));
            strokePaint.setColor(withAlpha(c2, 0.98f));
            c.drawRoundRect(tmpRect, clipR, clipR, strokePaint);
            // Tiny inner glowing magenta slit
            fillPaint.setColor(withAlpha(c2, 0.45f));
            c.drawRect(cx - clipW * 0.16f, cy - clipH * 0.26f, cx + clipW * 0.16f, cy + clipH * 0.26f, fillPaint);
            c.restoreToCount(sc);
        }
    }

    /**
     * Kasane Teto's iconic inverted-cone 5-ring hollow-mouth crimson twin-drills (\[Carátula]/)
     * drawn symmetrically behind the cover art. Zero per-frame heap allocations.
     */
    private void drawTetoTwinDrills(Canvas c, RectF rect, AppTheme th) {
        final Paint fillPaint = ctx.fillPaint;
        final Paint strokePaint = ctx.strokePaint;
        final Path wavePath = ctx.wavePath;
        final RectF tmpRect = ctx.tmpRect;
        final float w = rect.width();
        final float h = rect.height();
        final boolean isCard = w >= dp(28f);
        final int c1 = effAccent1(th);
        final int hiCol = lerpColor(c1, Color.rgb(255, 224, 232), 0.34f);
        final int darkCol = lerpColor(c1, Color.rgb(82, 12, 28), 0.50f);
        final int cavDark = lerpColor(c1, Color.rgb(42, 6, 16), 0.72f);
        final int outline = rgba(46, 8, 18, 0.88f);
        final float outlineW = isCard ? dp(0.75f) : dp(0.55f);

        float tSec = ctx.media.playing ? ((SystemClock.elapsedRealtime() - ctx.animStartMs) * 0.001f) : 0f;
        float bounce = ctx.media.playing ? ((float) Math.sin(tSec * 2.8f) * (isCard ? dp(0.75f) : dp(0.35f))) : 0f;

        float maxRx = isCard ? Math.max(dp(4.8f), w * 0.145f) : Math.max(dp(2.6f), w * 0.16f);
        float drillH = isCard ? (h * 0.90f) : (h * 0.84f);

        fillPaint.setShader(null);
        strokePaint.setShader(null);

        for (int side = -1; side <= 1; side += 2) {
            float topX = (side < 0) ? (rect.left - maxRx * 0.62f) : (rect.right + maxRx * 0.62f);
            float topY = rect.top + h * 0.14f + bounce * (side < 0 ? 1f : -0.7f);
            int sc = c.save();
            // Classic outward-tilted inverted cone angle matching reference
            c.rotate(side * -13f, topX, topY);

            // 1. Curled bottom pigtail tip under the 5th ring
            float tipTopY = topY + drillH * 0.82f;
            float tipBotY = topY + drillH;
            wavePath.reset();
            wavePath.moveTo(topX - maxRx * 0.24f, tipTopY);
            wavePath.quadTo(topX + side * maxRx * 0.38f, (tipTopY + tipBotY) * 0.55f, topX - side * maxRx * 0.08f, tipBotY);
            wavePath.quadTo(topX - side * maxRx * 0.32f, (tipTopY + tipBotY) * 0.58f, topX + maxRx * 0.20f, tipTopY);
            wavePath.close();
            fillPaint.setColor(withAlpha(darkCol, 0.96f));
            c.drawPath(wavePath, fillPaint);

            // 2. 5 stacked overlapping tapered horizontal ribbon coils (bottom to top)
            int rings = 5;
            float stackH = drillH * 0.84f;
            float rh = stackH / rings;
            for (int ri = rings - 1; ri >= 0; ri--) {
                float uTop = ri / (float) rings;
                float uBot = (ri + 1f) / (float) rings;
                float rxT = maxRx * (1.0f - 0.64f * uTop);
                float rxB = maxRx * (1.0f - 0.66f * uBot);
                float y0 = topY + uTop * stackH;
                float y1 = y0 + rh * 1.18f;
                float rad = Math.max(dp(0.9f), rh * 0.36f);

                // Tapered ribbon ring silhouette
                wavePath.reset();
                wavePath.moveTo(topX - rxT, y0);
                wavePath.lineTo(topX + rxT, y0);
                wavePath.quadTo(topX + rxB + dp(0.5f), (y0 + y1) * 0.55f, topX + rxB, y1);
                wavePath.quadTo(topX, y1 + rad * 0.45f, topX - rxB, y1);
                wavePath.quadTo(topX - rxB - dp(0.5f), (y0 + y1) * 0.55f, topX - rxT, y0);
                wavePath.close();

                int rCol = (ri % 2 == 0) ? withAlpha(c1, 0.98f) : withAlpha(lerpColor(c1, darkCol, 0.22f), 0.98f);
                fillPaint.setColor(rCol);
                c.drawPath(wavePath, fillPaint);
                strokePaint.setStrokeWidth(outlineW);
                strokePaint.setColor(outline);
                c.drawPath(wavePath, strokePaint);

                // Glossy rose-white specular streak on front face of each ring
                float hx = topX + side * rxB * 0.22f;
                strokePaint.setStrokeWidth(isCard ? dp(0.75f) : dp(0.5f));
                strokePaint.setColor(withAlpha(hiCol, 0.62f));
                c.drawLine(hx - rxB * 0.22f, y0 + rh * 0.55f, hx + rxB * 0.22f, y0 + rh * 0.62f, strokePaint);
            }

            // 3. Wide open hollow oval mouth at top of inverted-cone drill
            float mouthRy = Math.max(dp(1.1f), maxRx * 0.34f);
            tmpRect.set(topX - maxRx, topY - mouthRy, topX + maxRx, topY + mouthRy);
            fillPaint.setColor(withAlpha(c1, 0.99f));
            c.drawOval(tmpRect, fillPaint);
            strokePaint.setStrokeWidth(outlineW);
            strokePaint.setColor(outline);
            c.drawOval(tmpRect, strokePaint);
            // Dark burgundy hollow interior funnel
            tmpRect.set(topX - maxRx * 0.74f, topY - mouthRy * 0.60f, topX + maxRx * 0.74f, topY + mouthRy * 0.62f);
            fillPaint.setColor(withAlpha(cavDark, 0.98f));
            c.drawOval(tmpRect, fillPaint);
            c.restoreToCount(sc);
        }
    }

    /**
     * Kasane Teto foreground accents: curved top crimson ahoge (cowlick) + UTAU plum-crimson headphone cups.
     */
    private void drawTetoAhogeAndHeadphones(Canvas c, RectF rect, boolean isCircle, AppTheme th) {
        final Paint fillPaint = ctx.fillPaint;
        final Paint strokePaint = ctx.strokePaint;
        final Path wavePath = ctx.wavePath;
        final RectF tmpRect = ctx.tmpRect;
        final float w = rect.width();
        final float h = rect.height();
        final float cx = rect.centerX();
        final int c1 = effAccent1(th);
        final int c2 = effAccent2(th);
        final int outline = rgba(46, 8, 18, 0.88f);

        fillPaint.setShader(null);
        strokePaint.setShader(null);

        // 1. Curved crimson ahoge (cowlick) springing from top center
        float ahH = isCircle ? Math.max(dp(2.6f), Math.min(dp(3.8f), h * 0.14f)) : Math.max(dp(4.2f), Math.min(dp(6.4f), h * 0.13f));
        float ahW = ahH * 1.15f;
        float ax = cx + w * 0.02f;
        float ay = rect.top + dp(0.5f);
        wavePath.reset();
        wavePath.moveTo(ax - dp(1.0f), ay);
        wavePath.cubicTo(ax - dp(0.8f), ay - ahH * 0.85f, ax + ahW * 0.52f, ay - ahH * 1.18f, ax + ahW, ay - ahH * 0.52f);
        wavePath.cubicTo(ax + ahW * 0.55f, ay - ahH * 0.78f, ax + dp(0.8f), ay - ahH * 0.50f, ax + dp(1.1f), ay);
        wavePath.close();
        fillPaint.setColor(withAlpha(c1, 0.98f));
        c.drawPath(wavePath, fillPaint);
        strokePaint.setStrokeWidth(dp(0.6f));
        strokePaint.setColor(outline);
        c.drawPath(wavePath, strokePaint);

        // 2. UTAU dark-plum/crimson headphone cups tucked on mid-sides
        float cupW = Math.max(dp(2.0f), Math.min(dp(3.6f), w * 0.075f));
        float cupH = Math.max(dp(5.5f), Math.min(dp(11.5f), h * 0.25f));
        float cupY = rect.top + h * 0.46f;
        int cupCol = lerpColor(c1, Color.rgb(82, 26, 92), 0.58f);
        for (int side = -1; side <= 1; side += 2) {
            float hx = cx + side * (w * 0.50f - cupW * 0.15f);
            tmpRect.set(hx - cupW * 0.5f, cupY - cupH * 0.5f, hx + cupW * 0.5f, cupY + cupH * 0.5f);
            fillPaint.setColor(withAlpha(cupCol, 0.94f));
            c.drawRoundRect(tmpRect, cupW * 0.5f, cupW * 0.5f, fillPaint);
            strokePaint.setStrokeWidth(dp(0.7f));
            strokePaint.setColor(outline);
            c.drawRoundRect(tmpRect, cupW * 0.5f, cupW * 0.5f, strokePaint);
            tmpRect.set(hx - cupW * 0.22f, cupY - cupH * 0.24f, hx + cupW * 0.22f, cupY + cupH * 0.24f);
            fillPaint.setColor(withAlpha(c2, 0.68f));
            c.drawRoundRect(tmpRect, cupW * 0.22f, cupW * 0.22f, fillPaint);
        }
    }

    /**
     * Akita Neru's iconic long asymmetric electric-yellow side-ponytail sweeping off the left side
     * of the cover, keeping the right side clean and balanced.
     */
    private void drawNeruSidePonytail(Canvas c, RectF rect, AppTheme th) {
        final Paint fillPaint = ctx.fillPaint;
        final Paint strokePaint = ctx.strokePaint;
        final Path wavePath = ctx.wavePath;
        final float w = rect.width();
        final float h = rect.height();
        final boolean isCard = w >= dp(28f);
        final int c1 = effAccent1(th);
        final int c2 = effAccent2(th);
        final int hiCol = lerpColor(c1, Color.rgb(255, 255, 235), 0.40f);
        final int tipCol = lerpColor(c1, c2, 0.45f);
        final int outline = rgba(36, 28, 5, 0.80f);

        float tSec = ctx.media.playing ? ((SystemClock.elapsedRealtime() - ctx.animStartMs) * 0.001f) : 0f;
        float sway = ctx.media.playing ? ((float) Math.sin(tSec * 2.5f) * (isCard ? dp(1.1f) : dp(0.45f))) : 0f;
        float flare = isCard ? dp(7.6f) : Math.max(dp(3.2f), w * 0.18f);
        float drop = isCard ? dp(3.8f) : dp(1.6f);

        float rx = rect.left + dp(0.6f);
        float ry = rect.top + h * (isCard ? 0.10f : 0.17f);
        float tipX = rect.left - flare * 0.52f + sway;
        float tipY = rect.bottom + drop;

        fillPaint.setShader(null);
        strokePaint.setShader(null);

        // 1. Outer fluttering lock
        wavePath.reset();
        wavePath.moveTo(rx, ry + dp(0.6f));
        wavePath.cubicTo(rect.left - flare * 0.86f, rect.top + h * 0.14f, rect.left - flare * 1.05f + sway * 0.55f, rect.top + h * 0.54f, rect.left - flare * 0.96f + sway * 1.15f, rect.top + h * 0.82f + drop * 0.40f);
        wavePath.cubicTo(rect.left - flare * 0.66f + sway * 0.35f, rect.top + h * 0.56f, rect.left - flare * 0.44f, rect.top + h * 0.24f, rx, ry + dp(2.6f));
        wavePath.close();
        fillPaint.setColor(withAlpha(tipCol, 0.90f));
        c.drawPath(wavePath, fillPaint);
        strokePaint.setStrokeWidth(dp(0.55f));
        strokePaint.setColor(outline);
        c.drawPath(wavePath, strokePaint);

        // 2. Main fuller long yellow side-ponytail sweep
        wavePath.reset();
        wavePath.moveTo(rx, ry);
        wavePath.cubicTo(rect.left - flare * 0.82f, rect.top + h * 0.10f, rect.left - flare * 0.94f + sway * 0.55f, rect.top + h * 0.68f, tipX, tipY);
        wavePath.cubicTo(rect.left - flare * 0.26f + sway * 0.25f, rect.top + h * 0.66f, rect.left - flare * 0.20f, rect.top + h * 0.24f, rx + dp(0.4f), ry + dp(3.4f));
        wavePath.close();
        fillPaint.setColor(withAlpha(c1, 0.98f));
        c.drawPath(wavePath, fillPaint);
        strokePaint.setStrokeWidth(dp(0.68f));
        strokePaint.setColor(outline);
        c.drawPath(wavePath, strokePaint);

        // 3. Golden-white anime specular streak
        strokePaint.setStrokeWidth(isCard ? dp(0.95f) : dp(0.6f));
        strokePaint.setColor(withAlpha(hiCol, 0.78f));
        wavePath.reset();
        wavePath.moveTo(rect.left - flare * 0.28f, rect.top + h * 0.17f);
        wavePath.cubicTo(rect.left - flare * 0.70f, rect.top + h * 0.24f, rect.left - flare * 0.72f + sway * 0.35f, rect.top + h * 0.54f, rect.left - flare * 0.48f + sway * 0.55f, rect.top + h * 0.80f);
        c.drawPath(wavePath, strokePaint);
    }

    /**
     * Akita Neru foreground accents: angled black-yellow hair-clip on top-left + flip-phone LED pip top-right.
     */
    private void drawNeruClipAndLed(Canvas c, RectF rect, boolean isCircle, AppTheme th) {
        final Paint fillPaint = ctx.fillPaint;
        final Paint strokePaint = ctx.strokePaint;
        final RectF tmpRect = ctx.tmpRect;
        final float w = rect.width();
        final float h = rect.height();
        final boolean isCard = w >= dp(28f);
        final int c1 = effAccent1(th);
        final int c2 = effAccent2(th);

        fillPaint.setShader(null);
        strokePaint.setShader(null);

        float clipW = isCard ? dp(4.8f) : Math.max(dp(2.5f), w * 0.15f);
        float clipH = clipW * 1.55f;
        float hx = rect.left + (isCircle ? w * 0.12f : dp(1.2f));
        float hy = rect.top + (isCircle ? h * 0.17f : dp(2.4f));

        int sc = c.save();
        c.rotate(-34f, hx, hy);
        tmpRect.set(hx - clipW * 0.5f, hy - clipH * 0.5f, hx + clipW * 0.5f, hy + clipH * 0.5f);
        fillPaint.setColor(rgba(15, 15, 20, 0.98f));
        c.drawRoundRect(tmpRect, dp(1.0f), dp(1.0f), fillPaint);
        strokePaint.setStrokeWidth(isCard ? dp(1.1f) : dp(0.8f));
        strokePaint.setColor(withAlpha(c1, 0.98f));
        c.drawRoundRect(tmpRect, dp(1.0f), dp(1.0f), strokePaint);
        fillPaint.setColor(withAlpha(c2, 0.92f));
        c.drawRect(hx - clipW * 0.16f, hy - clipH * 0.26f, hx + clipW * 0.16f, hy + clipH * 0.26f, fillPaint);
        c.restoreToCount(sc);

        // Miniature flip-phone antenna LED pip on top-right
        float lx = rect.right - (isCircle ? w * 0.14f : dp(2.2f));
        float ly = hy + dp(0.6f);
        float ledR = isCard ? dp(1.75f) : dp(1.25f);
        fillPaint.setColor(withAlpha(c2, 0.34f));
        c.drawCircle(lx, ly, ledR + dp(1.1f), fillPaint);
        fillPaint.setColor(withAlpha(c1, 0.98f));
        c.drawCircle(lx, ly, ledR, fillPaint);
    }

    /**
     * DMC 5 Vergil Cover Frame: Forged Yamato steel bevel + cyan/violet diagonal slashes + 4-pt glint + antique gold Tsuba clasps.
     */
    private void drawYamatoSlashFrame(Canvas c, RectF rect, float radius, boolean isCircle, AppTheme th) {
        final Paint fillPaint = ctx.fillPaint;
        final Paint strokePaint = ctx.strokePaint;
        final RectF tmpRect = ctx.tmpRect;
        final float w = rect.width();
        final int c1 = effAccent1(th);
        final int c2 = effAccent2(th);
        final int gold = rgba(240, 207, 112, 0.96f);
        final int white = rgba(247, 252, 255, 0.98f);
        final float sl = Math.max(dp(5.5f), Math.min(dp(12.5f), w * 0.27f));

        fillPaint.setShader(null);
        strokePaint.setShader(null);

        // Crisp inner mirror-steel bevel
        if (!isCircle) {
            tmpRect.set(rect.left + dp(1.4f), rect.top + dp(1.4f), rect.right - dp(1.4f), rect.bottom - dp(1.4f));
            strokePaint.setStrokeWidth(dp(0.7f));
            strokePaint.setColor(rgba(230, 247, 255, 0.42f));
            c.drawRoundRect(tmpRect, Math.max(dp(1.2f), radius - dp(1.2f)), Math.max(dp(1.2f), radius - dp(1.2f)), strokePaint);
        }

        // Top-left spectral cyan Yamato blade slash + white core + 4-pt glint star
        drawTri(c, rect.left - dp(1.8f), rect.top + sl, rect.left - dp(1.8f), rect.top - dp(1.8f), rect.left + sl, rect.top - dp(1.8f), withAlpha(c1, 0.28f));
        strokePaint.setStrokeCap(Paint.Cap.ROUND);
        strokePaint.setStrokeWidth(dp(2.0f));
        strokePaint.setColor(withAlpha(c1, 0.98f));
        c.drawLine(rect.left - dp(1.6f), rect.top + sl, rect.left + sl, rect.top - dp(1.6f), strokePaint);
        strokePaint.setStrokeWidth(dp(0.85f));
        strokePaint.setColor(white);
        c.drawLine(rect.left - dp(0.6f), rect.top + sl * 0.84f, rect.left + sl * 0.84f, rect.top - dp(0.6f), strokePaint);
        float gx = rect.left + sl * 0.36f, gy = rect.top + sl * 0.36f - dp(0.8f);
        float gs = Math.max(dp(2.0f), Math.min(dp(3.8f), w * 0.085f));
        strokePaint.setStrokeWidth(dp(0.75f));
        c.drawLine(gx - gs, gy, gx + gs, gy, strokePaint);
        c.drawLine(gx, gy - gs, gx, gy + gs, strokePaint);

        // Bottom-right SDT royal violet counter-slash + white core
        drawTri(c, rect.right - sl, rect.bottom + dp(1.8f), rect.right + dp(1.8f), rect.bottom + dp(1.8f), rect.right + dp(1.8f), rect.bottom - sl, withAlpha(c2, 0.28f));
        strokePaint.setStrokeWidth(dp(2.0f));
        strokePaint.setColor(withAlpha(c2, 0.96f));
        c.drawLine(rect.right - sl, rect.bottom + dp(1.6f), rect.right + dp(1.6f), rect.bottom - sl, strokePaint);
        strokePaint.setStrokeWidth(dp(0.85f));
        strokePaint.setColor(white);
        c.drawLine(rect.right - sl * 0.84f, rect.bottom + dp(0.6f), rect.right + dp(0.6f), rect.bottom - sl * 0.84f, strokePaint);

        // Antique gold Tsuba corner clasps at top-right & bottom-left
        float arm = Math.max(dp(2.8f), Math.min(dp(6.0f), w * 0.14f));
        strokePaint.setStrokeWidth(dp(1.25f));
        strokePaint.setColor(gold);
        c.drawLine(rect.right - arm, rect.top - dp(0.7f), rect.right + dp(0.7f), rect.top - dp(0.7f), strokePaint);
        c.drawLine(rect.right + dp(0.7f), rect.top - dp(0.7f), rect.right + dp(0.7f), rect.top + arm, strokePaint);
        c.drawLine(rect.left - dp(0.7f), rect.bottom - arm, rect.left - dp(0.7f), rect.bottom + dp(0.7f), strokePaint);
        c.drawLine(rect.left - dp(0.7f), rect.bottom + dp(0.7f), rect.left + arm, rect.bottom + dp(0.7f), strokePaint);
        fillPaint.setColor(gold);
        c.drawCircle(rect.right + dp(0.4f), rect.top - dp(0.4f), dp(1.05f), fillPaint);
        c.drawCircle(rect.left - dp(0.4f), rect.bottom + dp(0.4f), dp(1.05f), fillPaint);

        // Card mode: top & bottom diamond katana crest pips
        if (!isCircle) {
            float cx = rect.centerX();
            drawTri(c, cx - dp(3.6f), rect.top - dp(0.4f), cx, rect.top - dp(2.8f), cx + dp(3.6f), rect.top - dp(0.4f), withAlpha(c1, 0.95f));
            drawTri(c, cx - dp(3.6f), rect.bottom + dp(0.4f), cx, rect.bottom + dp(2.8f), cx + dp(3.6f), rect.bottom + dp(0.4f), withAlpha(c2, 0.95f));
        }
    }

    /**
     * DMC 5 Dante Cover Frame: Brushed gunmetal inner bevel + sculpted SDT winged horns + molten claw clasps.
     */
    private void drawDevilCrestFrame(Canvas c, RectF rect, float radius, boolean isCircle, AppTheme th) {
        final Paint fillPaint = ctx.fillPaint;
        final Paint strokePaint = ctx.strokePaint;
        final RectF tmpRect = ctx.tmpRect;
        final float w = rect.width();
        final int c1 = effAccent1(th);
        final int c2 = effAccent2(th);
        final int gm = rgba(204, 209, 222, 0.78f);
        final int dk = rgba(61, 10, 15, 0.96f);
        final float sp = Math.max(dp(3.8f), Math.min(dp(8.4f), w * 0.19f));

        fillPaint.setShader(null);
        strokePaint.setShader(null);

        if (!isCircle) {
            tmpRect.set(rect.left + dp(0.8f), rect.top + dp(0.8f), rect.right - dp(0.8f), rect.bottom - dp(0.8f));
            strokePaint.setStrokeWidth(dp(0.75f));
            strokePaint.setColor(gm);
            c.drawRoundRect(tmpRect, Math.max(dp(1.5f), radius - dp(0.6f)), Math.max(dp(1.5f), radius - dp(0.6f)), strokePaint);
        }

        // Upper-left sculpted SDT winged horn
        drawTri(c, rect.left - dp(1.4f), rect.top + sp, rect.left - dp(2.2f), rect.top - dp(2.4f), rect.left + sp * 0.92f, rect.top - dp(1.2f), dk);
        drawTri(c, rect.left - dp(1.0f), rect.top + sp * 0.84f, rect.left - dp(1.8f), rect.top - dp(1.8f), rect.left + sp * 0.82f, rect.top - dp(0.8f), withAlpha(c1, 0.98f));
        strokePaint.setStrokeWidth(dp(0.8f));
        strokePaint.setColor(withAlpha(c2, 0.96f));
        c.drawLine(rect.left - dp(1.6f), rect.top - dp(1.6f), rect.left + sp * 0.76f, rect.top - dp(0.65f), strokePaint);
        fillPaint.setColor(gm);
        c.drawCircle(rect.left + dp(1.3f), rect.top + dp(1.3f), dp(0.85f), fillPaint);

        // Upper-right sculpted SDT winged horn
        drawTri(c, rect.right + dp(1.4f), rect.top + sp, rect.right + dp(2.2f), rect.top - dp(2.4f), rect.right - sp * 0.92f, rect.top - dp(1.2f), dk);
        drawTri(c, rect.right + dp(1.0f), rect.top + sp * 0.84f, rect.right + dp(1.8f), rect.top - dp(1.8f), rect.right - sp * 0.82f, rect.top - dp(0.8f), withAlpha(c1, 0.98f));
        c.drawLine(rect.right + dp(1.6f), rect.top - dp(1.6f), rect.right - sp * 0.76f, rect.top - dp(0.65f), strokePaint);
        c.drawCircle(rect.right - dp(1.3f), rect.top + dp(1.3f), dp(0.85f), fillPaint);

        // Lower molten claw-clasps
        drawTri(c, rect.left - dp(1.0f), rect.bottom - sp * 0.72f, rect.left - dp(1.3f), rect.bottom + dp(1.4f), rect.left + sp * 0.74f, rect.bottom + dp(1.0f), withAlpha(c2, 0.96f));
        drawTri(c, rect.right + dp(1.0f), rect.bottom - sp * 0.72f, rect.right + dp(1.3f), rect.bottom + dp(1.4f), rect.right - sp * 0.74f, rect.bottom + dp(1.0f), withAlpha(c2, 0.96f));
    }
}