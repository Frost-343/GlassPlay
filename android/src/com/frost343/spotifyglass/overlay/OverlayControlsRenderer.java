package com.frost343.spotifyglass.overlay;

import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.LinearGradient;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.RectF;
import android.graphics.Shader;
import android.graphics.Typeface;
import android.text.TextPaint;

import com.frost343.spotifyglass.AppPrefs;
import com.frost343.spotifyglass.AppTheme;
import com.frost343.spotifyglass.MediaState;

import static com.frost343.spotifyglass.overlay.OverlayDrawUtils.*;

/**
 * Renders themed transport/action buttons, speaker icon, and compact sliders.
 */
final class OverlayControlsRenderer {
    private final OverlayRenderContext ctx;

    OverlayControlsRenderer(OverlayRenderContext ctx) {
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

    void drawSlider(Canvas c, RectF hit, float ratio, AppTheme th) {
        final Paint fillPaint = ctx.fillPaint;
        final RectF tmpRect = ctx.tmpRect;
        float railH = dp(3.0f);
        float cy = hit.centerY();
        tmpRect.set(hit.left, cy - railH * 0.5f, hit.right, cy + railH * 0.5f);
        fillPaint.setShader(null);
        fillPaint.setColor(ctx.effRailBg(th));
        c.drawRoundRect(tmpRect, railH * 0.5f, railH * 0.5f, fillPaint);

        if (ratio > 0.004f) {
            tmpRect.set(hit.left, cy - railH * 0.5f, hit.left + Math.max(railH, hit.width() * ratio), cy + railH * 0.5f);
            fillPaint.setColor(ctx.effRailFg(th));
            c.drawRoundRect(tmpRect, railH * 0.5f, railH * 0.5f, fillPaint);
        }

        fillPaint.setColor(ctx.effThumb(th));
        c.drawCircle(hit.left + hit.width() * ratio, cy, dp(4.5f), fillPaint);
    }

    /**
     * Compact scaled inline Play/Pause & Next button rendered inside all 4 Pill sizes.
     */
    void drawPillInlineBtn(Canvas c, RectF rect, AppTheme th, String kind) {
        final Paint fillPaint = ctx.fillPaint;
        final Paint strokePaint = ctx.strokePaint;
        final Path iconPath = ctx.iconPath;
        final AppPrefs prefs = ctx.prefs;
        float cx = rect.centerX();
        float cy = rect.centerY();
        float r = Math.min(rect.width(), rect.height()) * 0.5f;
        int c1 = effAccent1(th);
        int c2 = effAccent2(th);
        boolean isPlayBtn = "PLAY".equals(kind) || "PAUSE".equals(kind);

        fillPaint.setShader(null);
        strokePaint.setShader(null);

        int bg;
        int bd;
        int fg;
        if (isPlayBtn) {
            if (th.button == AppTheme.ButtonStyle.MIKU_SYNTH || th.button == AppTheme.ButtonStyle.SPOTIFY_SOLID
                    || th.button == AppTheme.ButtonStyle.WA_CIRCLE || th.button == AppTheme.ButtonStyle.ZZZ_CHUNKY
                    || th.button == AppTheme.ButtonStyle.ASTRAL_GOLD || th.button == AppTheme.ButtonStyle.TAC_SWITCH
                    || th.button == AppTheme.ButtonStyle.SKILL_HEX
                    || th.button == AppTheme.ButtonStyle.TETO_DRILL || th.button == AppTheme.ButtonStyle.NERU_KEY) {
                bg = withAlpha(c1, 0.92f);
                boolean altBd = (th.button == AppTheme.ButtonStyle.MIKU_SYNTH
                        || th.button == AppTheme.ButtonStyle.TETO_DRILL
                        || th.button == AppTheme.ButtonStyle.NERU_KEY);
                bd = withAlpha(altBd ? c2 : c1, 0.95f);
                fg = Color.rgb(12, 16, 22);
            } else if (th.button == AppTheme.ButtonStyle.YAMATO_HILT) {
                bg = rgba(15, 28, 51, 0.94f);
                bd = withAlpha(c1, 0.95f);
                fg = rgba(240, 250, 255, 0.99f);
            } else if (th.button == AppTheme.ButtonStyle.DEVIL_TRIGGER) {
                bg = withAlpha(lerpColor(Color.rgb(24, 6, 8), c1, 0.56f), 0.95f);
                bd = withAlpha(c2, 0.95f);
                fg = rgba(248, 242, 232, 0.99f);
            } else if (th.button == AppTheme.ButtonStyle.YT_PLAYER) {
                bg = rgba(255, 255, 255, 0.94f);
                bd = Color.WHITE;
                fg = Color.rgb(15, 15, 18);
            } else if (th.button == AppTheme.ButtonStyle.HYPER_PILL || th.button == AppTheme.ButtonStyle.DISCORD_FLAT
                    || th.button == AppTheme.ButtonStyle.LIFE_BUBBLE || th.button == AppTheme.ButtonStyle.STONE_BLOCK) {
                bg = withAlpha(c1, 0.92f);
                bd = rgba(255, 255, 255, 0.45f);
                fg = Color.WHITE;
            } else {
                bg = withAlpha(c1, 0.28f);
                bd = withAlpha(c1, 0.78f);
                fg = th.textMain;
            }
        } else {
            bg = surfaceWithOp(ctx.effSurfaceBg(th), prefs.opacity);
            bd = ctx.effSurfaceBd(th);
            fg = th.textMain;
        }

        boolean squareLike = (th.button == AppTheme.ButtonStyle.CYBER_SQUARE
                || th.button == AppTheme.ButtonStyle.TACTILE_KEY
                || th.button == AppTheme.ButtonStyle.STONE_BLOCK
                || th.button == AppTheme.ButtonStyle.TAC_SWITCH
                || th.button == AppTheme.ButtonStyle.ZZZ_CHUNKY);
        if (squareLike) {
            float br = (th.button == AppTheme.ButtonStyle.STONE_BLOCK) ? dp(1.2f) : Math.min(r * 0.48f, dp(3.5f));
            fillPaint.setColor(bg);
            c.drawRoundRect(rect, br, br, fillPaint);
            strokePaint.setStrokeWidth(dp(0.8f));
            strokePaint.setColor(bd);
            c.drawRoundRect(rect, br, br, strokePaint);
        } else {
            fillPaint.setColor(bg);
            c.drawCircle(cx, cy, r, fillPaint);
            strokePaint.setStrokeWidth(dp(0.8f));
            strokePaint.setColor(bd);
            c.drawCircle(cx, cy, r, strokePaint);
        }

        // Scale icon proportionally to button radius (clean from 14dp Nano up to 20dp Large)
        float s = r * 0.50f;
        fillPaint.setColor(fg);
        if ("PLAY".equals(kind)) {
            iconPath.reset();
            iconPath.moveTo(cx - s * 0.55f, cy - s * 0.85f);
            iconPath.lineTo(cx + s * 0.95f, cy);
            iconPath.lineTo(cx - s * 0.55f, cy + s * 0.85f);
            iconPath.close();
            c.drawPath(iconPath, fillPaint);
        } else if ("PAUSE".equals(kind)) {
            float bw = Math.max(dp(1.3f), s * 0.46f);
            float gap = Math.max(dp(1.2f), s * 0.34f);
            float hh = s * 0.80f;
            c.drawRoundRect(cx - gap * 0.5f - bw, cy - hh, cx - gap * 0.5f, cy + hh, dp(0.6f), dp(0.6f), fillPaint);
            c.drawRoundRect(cx + gap * 0.5f, cy - hh, cx + gap * 0.5f + bw, cy + hh, dp(0.6f), dp(0.6f), fillPaint);
        } else if ("NEXT".equals(kind)) {
            float hh = s * 0.72f;
            iconPath.reset();
            iconPath.moveTo(cx - s * 0.78f, cy - hh);
            iconPath.lineTo(cx + s * 0.36f, cy);
            iconPath.lineTo(cx - s * 0.78f, cy + hh);
            iconPath.close();
            c.drawPath(iconPath, fillPaint);
            float barW = Math.max(dp(1.1f), s * 0.34f);
            c.drawRect(cx + s * 0.42f, cy - hh, cx + s * 0.42f + barW, cy + hh, fillPaint);
        }
    }

    void drawMiniCircleBtn(Canvas c, RectF rect, boolean active, AppTheme th, String kind) {
        final Paint fillPaint = ctx.fillPaint;
        final Paint strokePaint = ctx.strokePaint;
        final TextPaint textPaint = ctx.textPaint;
        final Path iconPath = ctx.iconPath;
        final RectF tmpRect = ctx.tmpRect;
        final AppPrefs prefs = ctx.prefs;
        final MediaState media = ctx.media;
        float cx = rect.centerX();
        float cy = rect.centerY();
        float r = rect.width() * 0.5f;
        boolean isPlay = r > dp(12f);
        int acc = effAccent1(th);
        float op = prefs.opacity;
        int sBg = surfaceWithOp(ctx.effSurfaceBg(th), op);
        int sBd = ctx.effSurfaceBd(th);

        int bg;
        int bd;
        int fg;
        float sw = dp(0.85f);

        if (th.button == AppTheme.ButtonStyle.SPOTIFY_SOLID && isPlay) {
            bg = withAlpha(acc, 0.98f);
            bd = acc;
            fg = Color.rgb(10, 20, 14);
        } else if (th.button == AppTheme.ButtonStyle.HYPER_PILL && isPlay) {
            bg = withAlpha(acc, 0.96f);
            bd = rgba(255, 210, 166, 0.55f);
            fg = Color.WHITE;
        } else if (th.button == AppTheme.ButtonStyle.TACTILE_KEY) {
            bg = (active && !isPlay) ? withAlpha(acc, 0.40f) : sBg;
            bd = active ? withAlpha(acc, 0.90f) : sBd;
            fg = th.textMain;
            sw = dp(1.0f);
        } else if (th.button == AppTheme.ButtonStyle.MINIMAL_GHOST) {
            bg = (active && !isPlay) ? withAlpha(acc, 0.26f) : Color.TRANSPARENT;
            bd = (isPlay || active) ? rgba(255, 255, 255, 0.45f) : Color.TRANSPARENT;
            fg = th.textMain;
        } else if (th.button == AppTheme.ButtonStyle.WA_CIRCLE) {
            if (isPlay) {
                bg = withAlpha(acc, 0.96f);
                bd = acc;
                fg = Color.rgb(11, 20, 26);
                sw = dp(0.9f);
            } else {
                bg = active ? withAlpha(acc, 0.36f) : sBg;
                bd = active ? withAlpha(acc, 0.85f) : sBd;
                fg = th.textMain;
                sw = dp(0.85f);
            }
        } else if (th.button == AppTheme.ButtonStyle.YT_PLAYER) {
            if (isPlay) {
                bg = rgba(255, 255, 255, 0.97f);
                bd = Color.WHITE;
                fg = Color.rgb(15, 15, 18);
                sw = dp(0.9f);
            } else {
                bg = active ? withAlpha(acc, 0.34f) : sBg;
                bd = active ? withAlpha(acc, 0.85f) : sBd;
                fg = Color.WHITE;
                sw = dp(0.85f);
            }
        } else if (th.button == AppTheme.ButtonStyle.FILIGREE_MEDALLION) {
            int c2 = effAccent2(th);
            if (isPlay) {
                bg = ctx.retintColor(rgba(219, 230, 245, 0.96f), withAlpha(acc, 0.96f), 0.72f);
                bd = withAlpha(c2, 0.95f);
                fg = Color.rgb(15, 20, 31);
                sw = dp(1.1f);
            } else {
                bg = active ? withAlpha(c2, 0.32f) : sBg;
                bd = active ? withAlpha(c2, 0.90f) : sBd;
                fg = th.textMain;
                sw = dp(0.9f);
            }
        } else if (th.button == AppTheme.ButtonStyle.ZZZ_CHUNKY) {
            int c2 = effAccent2(th);
            if (isPlay) {
                bg = withAlpha(acc, 0.98f);
                bd = rgba(8, 8, 10, 0.96f);
                fg = Color.rgb(15, 15, 18);
                sw = dp(1.35f);
            } else {
                bg = active ? withAlpha(c2, 0.36f) : sBg;
                bd = active ? withAlpha(c2, 0.95f) : withAlpha(acc, 0.58f);
                fg = Color.WHITE;
                sw = dp(1.0f);
            }
        } else if (th.button == AppTheme.ButtonStyle.ASTRAL_GOLD) {
            if (isPlay) {
                bg = withAlpha(acc, 0.96f);
                bd = rgba(255, 245, 209, 0.95f);
                fg = Color.rgb(13, 18, 38);
                sw = dp(1.05f);
            } else {
                bg = active ? withAlpha(acc, 0.30f) : sBg;
                bd = withAlpha(acc, active ? 0.92f : 0.46f);
                fg = th.textMain;
                sw = dp(0.9f);
            }
        } else if (th.button == AppTheme.ButtonStyle.DISCORD_FLAT) {
            if (isPlay) {
                bg = withAlpha(acc, 0.97f);
                bd = acc;
                fg = Color.WHITE;
                sw = dp(0.8f);
            } else {
                bg = active ? withAlpha(acc, 0.42f) : sBg;
                bd = active ? withAlpha(acc, 0.90f) : sBd;
                fg = Color.WHITE;
                sw = dp(0.8f);
            }
        } else if (th.button == AppTheme.ButtonStyle.STONE_BLOCK) {
            int c2 = effAccent2(th);
            if (isPlay) {
                bg = ctx.retintColor(rgba(88, 168, 60, 0.97f), withAlpha(acc, 0.97f), 0.92f);
                bd = rgba(13, 18, 13, 0.92f);
                fg = Color.WHITE;
                sw = dp(1.1f);
            } else {
                bg = active ? withAlpha(c2, 0.42f) : sBg;
                bd = active ? withAlpha(c2, 0.90f) : sBd;
                fg = Color.WHITE;
                sw = dp(1.0f);
            }
        } else if (th.button == AppTheme.ButtonStyle.TAC_SWITCH) {
            if (isPlay) {
                bg = withAlpha(acc, 0.96f);
                bd = acc;
                fg = Color.rgb(20, 26, 23);
                sw = dp(1.0f);
            } else {
                bg = active ? withAlpha(acc, 0.32f) : sBg;
                bd = active ? withAlpha(acc, 0.95f) : sBd;
                fg = Color.WHITE;
                sw = dp(0.9f);
            }
        } else if (th.button == AppTheme.ButtonStyle.LIFE_BUBBLE) {
            if (isPlay) {
                bg = withAlpha(acc, 0.96f);
                bd = rgba(255, 255, 255, 0.90f);
                fg = Color.WHITE;
                sw = dp(1.1f);
            } else {
                bg = active ? withAlpha(acc, 0.26f) : rgba(255, 255, 255, surfaceAlphaVal(0.80f, op));
                bd = active ? withAlpha(acc, 0.88f) : withAlpha(effAccent2(th), 0.38f);
                fg = th.textMain;
                sw = dp(0.95f);
            }
        } else if (th.button == AppTheme.ButtonStyle.SKILL_HEX) {
            if (isPlay) {
                bg = withAlpha(acc, 0.96f);
                bd = rgba(255, 242, 199, 0.96f);
                fg = rgba(13, 20, 46, 0.98f);
                sw = dp(1.25f);
            } else {
                bg = active ? withAlpha(acc, 0.32f) : sBg;
                bd = active ? withAlpha(acc, 0.96f) : withAlpha(acc, 0.52f);
                fg = rgba(250, 245, 230, 0.98f);
                sw = dp(0.95f);
            }
        } else if (th.button == AppTheme.ButtonStyle.MIKU_SYNTH) {
            int c2 = effAccent2(th);
            if (isPlay) {
                bg = withAlpha(acc, 0.96f);
                bd = withAlpha(c2, 0.95f);
                fg = Color.rgb(12, 18, 28);
                sw = dp(1.25f);
            } else {
                bg = active ? withAlpha(c2, 0.36f) : ctx.retintColor(rgba(16, 26, 38, surfaceAlphaVal(0.86f, op)), sBg, 0.85f);
                bd = active ? withAlpha(c2, 0.94f) : withAlpha(acc, 0.54f);
                fg = th.textMain;
                sw = dp(0.95f);
            }
        } else if (th.button == AppTheme.ButtonStyle.TETO_DRILL) {
            int c2 = effAccent2(th);
            if (isPlay) {
                bg = withAlpha(acc, 0.96f);
                bd = withAlpha(c2, 0.96f);
                fg = Color.rgb(26, 8, 13);
                sw = dp(1.3f);
            } else {
                bg = active ? withAlpha(acc, 0.36f) : ctx.retintColor(rgba(36, 15, 25, surfaceAlphaVal(0.86f, op)), sBg, 0.85f);
                bd = active ? withAlpha(c2, 0.94f) : withAlpha(c2, 0.56f);
                fg = th.textMain;
                sw = dp(1.0f);
            }
        } else if (th.button == AppTheme.ButtonStyle.NERU_KEY) {
            int c2 = effAccent2(th);
            if (isPlay) {
                bg = withAlpha(acc, 0.96f);
                bd = withAlpha(c2, 0.94f);
                fg = Color.rgb(15, 15, 20);
                sw = dp(1.3f);
            } else {
                bg = active ? withAlpha(acc, 0.34f) : ctx.retintColor(rgba(23, 23, 28, surfaceAlphaVal(0.88f, op)), sBg, 0.85f);
                bd = active ? withAlpha(c2, 0.94f) : withAlpha(acc, 0.56f);
                fg = th.textMain;
                sw = dp(1.05f);
            }
        } else if (th.button == AppTheme.ButtonStyle.YAMATO_HILT) {
            int c2 = effAccent2(th);
            if (isPlay) {
                bg = rgba(15, 28, 51, 0.95f);
                bd = withAlpha(acc, 0.96f);
                fg = rgba(240, 250, 255, 0.99f);
                sw = dp(1.35f);
            } else {
                bg = active ? withAlpha(acc, 0.34f) : ctx.retintColor(rgba(13, 20, 38, surfaceAlphaVal(0.88f, op)), sBg, 0.85f);
                bd = active ? withAlpha(c2, 0.94f) : withAlpha(acc, 0.54f);
                fg = th.textMain;
                sw = dp(1.0f);
            }
        } else if (th.button == AppTheme.ButtonStyle.DEVIL_TRIGGER) {
            int c2 = effAccent2(th);
            if (isPlay) {
                bg = withAlpha(lerpColor(Color.rgb(18, 5, 6), acc, 0.54f), 0.96f);
                bd = withAlpha(c2, 0.96f);
                fg = rgba(247, 242, 232, 0.99f);
                sw = dp(1.35f);
            } else {
                bg = active ? withAlpha(acc, 0.38f) : ctx.retintColor(rgba(26, 14, 17, surfaceAlphaVal(0.88f, op)), sBg, 0.85f);
                bd = active ? withAlpha(c2, 0.94f) : rgba(173, 178, 191, 0.52f);
                fg = th.textMain;
                sw = dp(0.95f);
            }
        } else if (th.button == AppTheme.ButtonStyle.AERO_ORB) {
            int c2 = effAccent2(th);
            if (isPlay) {
                bg = withAlpha(c2, 0.88f);
                bd = rgba(255, 255, 255, 0.88f);
                fg = Color.WHITE;
                sw = dp(1.1f);
            } else {
                bg = active ? withAlpha(acc, 0.45f) : sBg;
                bd = rgba(255, 255, 255, 0.68f);
                fg = th.textMain;
                sw = dp(0.95f);
            }
        } else if (th.button == AppTheme.ButtonStyle.CYBER_SQUARE) {
            bg = active ? withAlpha(acc, 0.30f) : sBg;
            bd = (active || isPlay) ? withAlpha(acc, 0.90f) : sBd;
            fg = th.textMain;
            sw = dp(1.1f);
        } else if (th.button == AppTheme.ButtonStyle.SOFT_PILL) {
            bg = active ? withAlpha(acc, 0.34f) : sBg;
            bd = active ? withAlpha(acc, 0.88f) : sBd;
            fg = th.textMain;
            sw = dp(1.15f);
        } else {
            if (active && isPlay) {
                bg = th.isLight ? rgba(255, 255, 255, surfaceAlphaVal(0.56f, op)) : rgba(255, 255, 255, 0.22f);
            } else if (active) {
                bg = withAlpha(acc, 0.36f);
            } else {
                bg = sBg;
            }
            bd = (active && !isPlay) ? withAlpha(acc, 0.85f) : sBd;
            fg = (active && !isPlay) ? Color.WHITE : th.textMain;
        }

        fillPaint.setShader(null);
        strokePaint.setShader(null);
        strokePaint.setStrokeWidth(sw);

        if (th.button == AppTheme.ButtonStyle.ROUNDED_SQUARE
                || th.button == AppTheme.ButtonStyle.CYBER_SQUARE
                || th.button == AppTheme.ButtonStyle.HYPER_PILL
                || th.button == AppTheme.ButtonStyle.TACTILE_KEY
                || th.button == AppTheme.ButtonStyle.ZZZ_CHUNKY
                || th.button == AppTheme.ButtonStyle.DISCORD_FLAT
                || th.button == AppTheme.ButtonStyle.STONE_BLOCK
                || th.button == AppTheme.ButtonStyle.TAC_SWITCH
                || (th.button == AppTheme.ButtonStyle.MIKU_SYNTH && !isPlay)
                || (th.button == AppTheme.ButtonStyle.TETO_DRILL && !isPlay)
                || th.button == AppTheme.ButtonStyle.NERU_KEY
                || (th.button == AppTheme.ButtonStyle.YAMATO_HILT && !isPlay)
                || (th.button == AppTheme.ButtonStyle.DEVIL_TRIGGER && !isPlay)) {
            float br;
            if (th.button == AppTheme.ButtonStyle.CYBER_SQUARE || th.button == AppTheme.ButtonStyle.TACTILE_KEY) {
                br = dp(3.2f);
            } else if (th.button == AppTheme.ButtonStyle.HYPER_PILL) {
                br = isPlay ? dp(10.5f) : dp(7.5f);
            } else if (th.button == AppTheme.ButtonStyle.TETO_DRILL) {
                br = Math.min(rect.width(), rect.height()) * 0.42f;
            } else if (th.button == AppTheme.ButtonStyle.NERU_KEY) {
                br = isPlay ? dp(5.2f) : dp(3.4f);
            } else if (th.button == AppTheme.ButtonStyle.YAMATO_HILT) {
                br = dp(3.5f);
            } else if (th.button == AppTheme.ButtonStyle.DEVIL_TRIGGER) {
                br = dp(4.5f);
            } else if (th.button == AppTheme.ButtonStyle.ZZZ_CHUNKY || th.button == AppTheme.ButtonStyle.DISCORD_FLAT
                    || th.button == AppTheme.ButtonStyle.MIKU_SYNTH) {
                br = dp(6.2f);
            } else if (th.button == AppTheme.ButtonStyle.TAC_SWITCH) {
                br = dp(2.4f);
            } else if (th.button == AppTheme.ButtonStyle.STONE_BLOCK) {
                br = dp(0.9f);
            } else {
                br = dp(5.5f);
            }
            if (th.button == AppTheme.ButtonStyle.ZZZ_CHUNKY) {
                // Comic hard-shadow offset
                tmpRect.set(rect.left + dp(1.5f), rect.top + dp(1.5f), rect.right + dp(1.5f), rect.bottom + dp(1.5f));
                fillPaint.setColor(rgba(0, 0, 0, 0.72f));
                c.drawRoundRect(tmpRect, br, br, fillPaint);
            }
            if (Color.alpha(bg) > 0) {
                fillPaint.setColor(bg);
                c.drawRoundRect(rect, br, br, fillPaint);
            }
            if (Color.alpha(bd) > 0) {
                strokePaint.setColor(bd);
                c.drawRoundRect(rect, br, br, strokePaint);
            }
            if (th.button == AppTheme.ButtonStyle.ZZZ_CHUNKY) {
                int c2 = effAccent2(th);
                if (isPlay) {
                    strokePaint.setStrokeWidth(dp(0.95f));
                    strokePaint.setColor(rgba(255, 255, 255, 0.48f));
                    c.drawLine(rect.left + dp(4.5f), rect.top + dp(1.4f), rect.right - dp(4.5f), rect.top + dp(1.4f), strokePaint);
                    // Bold diagonal c2 corner racing slash at bottom-right
                    drawTri(c,
                            rect.right - dp(7.6f), rect.bottom - dp(1.1f),
                            rect.right - dp(1.1f), rect.bottom - dp(7.6f),
                            rect.right - dp(1.1f), rect.bottom - dp(1.1f),
                            withAlpha(c2, 0.96f));
                } else {
                    // Tiny c2 corner indicator pip at bottom-right
                    fillPaint.setColor(withAlpha(c2, 0.92f));
                    c.drawRect(rect.right - dp(3.6f), rect.bottom - dp(3.6f), rect.right - dp(1.9f), rect.bottom - dp(1.9f), fillPaint);
                }
            }
            if (th.button == AppTheme.ButtonStyle.STONE_BLOCK) {
                if (isPlay) {
                    strokePaint.setStrokeWidth(dp(1.3f));
                    strokePaint.setColor(rgba(150, 219, 102, 0.85f));
                    c.drawLine(rect.left + dp(1.2f), rect.top + dp(1.2f), rect.right - dp(1.2f), rect.top + dp(1.2f), strokePaint);
                    c.drawLine(rect.left + dp(1.2f), rect.top + dp(1.2f), rect.left + dp(1.2f), rect.bottom - dp(1.2f), strokePaint);
                    strokePaint.setStrokeWidth(dp(1.5f));
                    strokePaint.setColor(rgba(36, 92, 26, 0.90f));
                    c.drawLine(rect.left + dp(1.2f), rect.bottom - dp(1.3f), rect.right - dp(1.2f), rect.bottom - dp(1.3f), strokePaint);
                    c.drawLine(rect.right - dp(1.3f), rect.top + dp(1.2f), rect.right - dp(1.3f), rect.bottom - dp(1.2f), strokePaint);
                } else {
                    strokePaint.setStrokeWidth(dp(1.15f));
                    strokePaint.setColor(rgba(184, 199, 194, 0.38f));
                    c.drawLine(rect.left + dp(1.2f), rect.top + dp(1.2f), rect.right - dp(1.2f), rect.top + dp(1.2f), strokePaint);
                    c.drawLine(rect.left + dp(1.2f), rect.top + dp(1.2f), rect.left + dp(1.2f), rect.bottom - dp(1.2f), strokePaint);
                    strokePaint.setStrokeWidth(dp(1.4f));
                    strokePaint.setColor(rgba(10, 13, 15, 0.58f));
                    c.drawLine(rect.left + dp(1.2f), rect.bottom - dp(1.3f), rect.right - dp(1.2f), rect.bottom - dp(1.3f), strokePaint);
                    c.drawLine(rect.right - dp(1.3f), rect.top + dp(1.2f), rect.right - dp(1.3f), rect.bottom - dp(1.2f), strokePaint);
                }
            } else if (th.button == AppTheme.ButtonStyle.ROUNDED_SQUARE) {
                strokePaint.setStrokeWidth(dp(0.8f));
                strokePaint.setColor(rgba(236, 239, 244, 0.34f));
                c.drawLine(rect.left + dp(4f), rect.top + dp(1.1f), rect.right - dp(4f), rect.top + dp(1.1f), strokePaint);
            } else if (th.button == AppTheme.ButtonStyle.CYBER_SQUARE) {
                strokePaint.setStrokeWidth(dp(0.85f));
                strokePaint.setColor(withAlpha(acc, 0.54f));
                c.drawLine(rect.left + dp(2.8f), rect.top + dp(1.1f), rect.right - dp(2.8f), rect.top + dp(1.1f), strokePaint);
                if (isPlay) {
                    strokePaint.setStrokeWidth(dp(1.0f));
                    strokePaint.setColor(withAlpha(effAccent2(th), 0.90f));
                    float tk = dp(3.5f);
                    c.drawLine(rect.left + dp(1.2f), rect.top + dp(1.2f), rect.left + dp(1.2f) + tk, rect.top + dp(1.2f), strokePaint);
                    c.drawLine(rect.right - dp(1.2f) - tk, rect.bottom - dp(1.2f), rect.right - dp(1.2f), rect.bottom - dp(1.2f), strokePaint);
                }
            } else if (th.button == AppTheme.ButtonStyle.HYPER_PILL) {
                tmpRect.set(rect.left + dp(4f), rect.top + dp(1.4f), rect.right - dp(4f), rect.top + dp(3.8f));
                fillPaint.setColor(rgba(255, 255, 255, isPlay ? 0.30f : 0.16f));
                c.drawRoundRect(tmpRect, dp(1.2f), dp(1.2f), fillPaint);
            } else if (th.button == AppTheme.ButtonStyle.MIKU_SYNTH && !isPlay) {
                // Synth-pad top teal bevel + mini magenta LED pip
                strokePaint.setStrokeWidth(dp(0.85f));
                strokePaint.setColor(withAlpha(acc, 0.56f));
                c.drawLine(rect.left + dp(4f), rect.top + dp(1.2f), rect.right - dp(4f), rect.top + dp(1.2f), strokePaint);
                fillPaint.setColor(withAlpha(active ? acc : effAccent2(th), 0.90f));
                c.drawCircle(cx, rect.bottom - dp(2.2f), dp(0.85f), fillPaint);
            } else if (th.button == AppTheme.ButtonStyle.TAC_SWITCH && !isPlay) {
                fillPaint.setColor(withAlpha(acc, 0.85f));
                c.drawRect(rect.left + dp(2f), rect.top + dp(4.5f), rect.left + dp(3.5f), rect.bottom - dp(4.5f), fillPaint);
            }
            if (th.button == AppTheme.ButtonStyle.TACTILE_KEY) {
                strokePaint.setStrokeWidth(dp(0.8f));
                strokePaint.setColor(rgba(255, 224, 168, 0.34f));
                c.drawLine(rect.left + dp(2.5f), rect.top + dp(1.1f), rect.right - dp(2.5f), rect.top + dp(1.1f), strokePaint);
                strokePaint.setColor(rgba(0, 0, 0, 0.45f));
                c.drawLine(rect.left + dp(2.5f), rect.bottom - dp(1.1f), rect.right - dp(2.5f), rect.bottom - dp(1.1f), strokePaint);
                if (isPlay) {
                    fillPaint.setColor(media.playing ? withAlpha(acc, 0.98f) : rgba(232, 168, 72, 0.32f));
                    c.drawCircle(cx, rect.top + dp(3.6f), dp(1.3f), fillPaint);
                }
            } else if (th.button == AppTheme.ButtonStyle.TETO_DRILL) {
                int c2 = effAccent2(th);
                fillPaint.setColor(withAlpha(c2, active ? 0.98f : 0.72f));
                c.drawRoundRect(cx - dp(3.0f), rect.bottom - dp(2.4f), cx + dp(3.0f), rect.bottom - dp(1.2f), dp(0.6f), dp(0.6f), fillPaint);
            } else if (th.button == AppTheme.ButtonStyle.NERU_KEY) {
                int c2 = effAccent2(th);
                if (isPlay) {
                    // 4 directional Keitai D-Pad tick notches (N/S/E/W)
                    fillPaint.setColor(rgba(15, 15, 20, 0.72f));
                    c.drawRect(cx - dp(2.4f), rect.top + dp(1.8f), cx + dp(2.4f), rect.top + dp(2.8f), fillPaint);
                    c.drawRect(cx - dp(2.4f), rect.bottom - dp(2.8f), cx + dp(2.4f), rect.bottom - dp(1.8f), fillPaint);
                    c.drawRect(rect.left + dp(1.8f), cy - dp(2.4f), rect.left + dp(2.8f), cy + dp(2.4f), fillPaint);
                    c.drawRect(rect.right - dp(2.8f), cy - dp(2.4f), rect.right - dp(1.8f), cy + dp(2.4f), fillPaint);
                } else {
                    strokePaint.setStrokeWidth(dp(0.75f));
                    strokePaint.setColor(withAlpha(acc, 0.45f));
                    c.drawLine(rect.left + dp(2.5f), rect.top + dp(0.9f), rect.right - dp(2.5f), rect.top + dp(0.9f), strokePaint);
                    fillPaint.setColor(withAlpha(active ? c2 : acc, 0.84f));
                    c.drawRect(cx - dp(3.8f), rect.bottom - dp(2.5f), cx + dp(3.8f), rect.bottom - dp(1.3f), fillPaint);
                }
            } else if (th.button == AppTheme.ButtonStyle.YAMATO_HILT) {
                int c2 = effAccent2(th);
                strokePaint.setStrokeWidth(dp(0.8f));
                strokePaint.setColor(rgba(240, 252, 255, 0.50f));
                c.drawLine(rect.left + dp(2.8f), rect.top + dp(0.9f), rect.right - dp(2.8f), rect.top + dp(0.9f), strokePaint);
                // Gold top-left & SDT violet bottom-right corner bevel slashes
                strokePaint.setStrokeWidth(dp(1.0f));
                strokePaint.setColor(rgba(240, 207, 112, 0.92f));
                c.drawLine(rect.left + dp(0.9f), rect.top + dp(3.8f), rect.left + dp(3.8f), rect.top + dp(0.9f), strokePaint);
                strokePaint.setColor(withAlpha(c2, 0.90f));
                c.drawLine(rect.right - dp(3.8f), rect.bottom - dp(0.9f), rect.right - dp(0.9f), rect.bottom - dp(3.8f), strokePaint);
            } else if (th.button == AppTheme.ButtonStyle.DEVIL_TRIGGER) {
                int c2 = effAccent2(th);
                strokePaint.setStrokeWidth(dp(0.75f));
                strokePaint.setColor(rgba(235, 238, 245, 0.45f));
                c.drawLine(rect.left + dp(3.8f), rect.top + dp(1.0f), rect.right - dp(3.8f), rect.top + dp(1.0f), strokePaint);
                fillPaint.setColor(withAlpha(active ? c2 : acc, 0.90f));
                c.drawRect(cx - dp(3.8f), rect.bottom - dp(2.4f), cx + dp(3.8f), rect.bottom - dp(1.2f), fillPaint);
            }
        } else {
            if (Color.alpha(bg) > 0) {
                fillPaint.setColor(bg);
                c.drawCircle(cx, cy, r, fillPaint);
            }
            if (Color.alpha(bd) > 0) {
                strokePaint.setColor(bd);
                c.drawCircle(cx, cy, r, strokePaint);
            }
            if (th.button == AppTheme.ButtonStyle.AERO_ORB) {
                // Bottom cyan inner glow
                tmpRect.set(cx - r * 0.58f, cy + r * 0.04f, cx + r * 0.58f, cy + r * 0.64f);
                fillPaint.setColor(withAlpha(acc, isPlay ? 0.55f : 0.28f));
                c.drawOval(tmpRect, fillPaint);
                // Upper white dome specular highlight
                tmpRect.set(cx - r * 0.68f, cy - r * 0.72f, cx + r * 0.68f, cy);
                fillPaint.setColor(rgba(255, 255, 255, isPlay ? 0.46f : 0.34f));
                c.drawOval(tmpRect, fillPaint);
            } else if (th.button == AppTheme.ButtonStyle.FILIGREE_MEDALLION && r > dp(3.5f)) {
                int c2 = effAccent2(th);
                float ir = r - dp(1.8f);
                strokePaint.setStrokeWidth(dp(0.7f));
                strokePaint.setColor(withAlpha(c2, 0.65f));
                c.drawCircle(cx, cy, ir, strokePaint);
                if (isPlay) {
                    fillPaint.setColor(withAlpha(c2, 0.95f));
                    for (int i = 0; i < 4; i++) {
                        double a = i * Math.PI * 0.5;
                        c.drawCircle(cx + (float) Math.cos(a) * ir, cy + (float) Math.sin(a) * ir, dp(0.9f), fillPaint);
                    }
                }
            } else if (th.button == AppTheme.ButtonStyle.ASTRAL_GOLD && isPlay) {
                float or = r + dp(1.7f);
                strokePaint.setStrokeWidth(dp(0.75f));
                strokePaint.setColor(withAlpha(effAccent2(th), 0.45f));
                c.drawCircle(cx, cy, or, strokePaint);
                fillPaint.setColor(withAlpha(acc, 0.95f));
                for (int i = 0; i < 2; i++) {
                    double a = -0.6 + i * Math.PI;
                    c.drawCircle(cx + (float) Math.cos(a) * or, cy + (float) Math.sin(a) * or, dp(0.95f), fillPaint);
                }
            } else if (th.button == AppTheme.ButtonStyle.LIFE_BUBBLE && isPlay) {
                tmpRect.set(cx - r * 0.62f, cy - r * 0.72f, cx + r * 0.62f, cy - r * 0.04f);
                fillPaint.setColor(rgba(255, 255, 255, 0.30f));
                c.drawOval(tmpRect, fillPaint);
            } else if (th.button == AppTheme.ButtonStyle.SKILL_HEX && isPlay) {
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.95f));
                strokePaint.setColor(withAlpha(effAccent2(th), 0.62f));
                c.drawCircle(cx, cy, r + dp(1.7f), strokePaint);
                // 4 golden N/S/E/W ultimate skill ring ticks
                strokePaint.setColor(withAlpha(acc, 0.92f));
                strokePaint.setStrokeWidth(dp(1.0f));
                c.drawLine(cx, cy - r - dp(0.8f), cx, cy - r - dp(2.6f), strokePaint);
                c.drawLine(cx, cy + r + dp(0.8f), cx, cy + r + dp(2.6f), strokePaint);
                c.drawLine(cx - r - dp(0.8f), cy, cx - r - dp(2.6f), cy, strokePaint);
                c.drawLine(cx + r + dp(0.8f), cy, cx + r + dp(2.6f), cy, strokePaint);
                tmpRect.set(cx - r * 0.58f, cy - r * 0.68f, cx + r * 0.58f, cy - r * 0.08f);
                fillPaint.setColor(rgba(255, 250, 219, 0.28f));
                c.drawOval(tmpRect, fillPaint);
                // Emerald-Green Ultimate-Ready indicator orb at top-right
                float ux = cx + r * 0.72f, uy = cy - r * 0.72f;
                fillPaint.setColor(rgba(13, 20, 46, 0.96f));
                c.drawCircle(ux, uy, dp(2.3f), fillPaint);
                fillPaint.setColor(rgba(46, 232, 108, 0.98f));
                c.drawCircle(ux, uy, dp(1.55f), fillPaint);
            } else if (th.button == AppTheme.ButtonStyle.SKILL_HEX) {
                fillPaint.setColor(withAlpha(effAccent2(th), 0.92f));
                c.drawCircle(cx, cy + r - dp(0.4f), dp(0.95f), fillPaint);
            } else if (th.button == AppTheme.ButtonStyle.GLASS_CIRCLE) {
                // iOS 26 Liquid Glass upper crescent sheen + delicate inner play ring
                tmpRect.set(cx - r * 0.62f, cy - r * 0.72f, cx + r * 0.62f, cy - r * 0.06f);
                fillPaint.setColor(rgba(255, 255, 255, isPlay ? 0.28f : 0.18f));
                c.drawOval(tmpRect, fillPaint);
                if (isPlay) {
                    strokePaint.setStrokeWidth(dp(0.75f));
                    strokePaint.setColor(rgba(255, 255, 255, th.isLight ? 0.55f : 0.28f));
                    c.drawCircle(cx, cy, r - dp(1.5f), strokePaint);
                }
            } else if (th.button == AppTheme.ButtonStyle.MIKU_SYNTH && isPlay) {
                int c2 = effAccent2(th);
                float or = r + dp(1.8f);
                strokePaint.setStrokeWidth(dp(0.95f));
                strokePaint.setColor(withAlpha(c2, 0.58f));
                c.drawCircle(cx, cy, or, strokePaint);
                // 2 orbiting holographic nodes
                double spin = media.playing ? ((android.os.SystemClock.elapsedRealtime() - ctx.animStartMs) * 0.0022) : -0.7;
                fillPaint.setColor(withAlpha(c2, 0.98f));
                for (int i = 0; i < 2; i++) {
                    double a = spin + i * Math.PI;
                    c.drawCircle(cx + (float) Math.cos(a) * or, cy + (float) Math.sin(a) * or, dp(1.15f), fillPaint);
                }
                tmpRect.set(cx - r * 0.58f, cy - r * 0.68f, cx + r * 0.58f, cy - r * 0.06f);
                fillPaint.setColor(rgba(255, 255, 255, 0.24f));
                c.drawOval(tmpRect, fillPaint);
            } else if (th.button == AppTheme.ButtonStyle.TETO_DRILL && isPlay) {
                // Tailored Brass & Crimson Coat-Button Medallion with 4 cardinal studs
                int c2 = effAccent2(th);
                strokePaint.setStrokeWidth(dp(1.4f));
                strokePaint.setColor(withAlpha(c2, 0.92f));
                c.drawCircle(cx, cy, r + dp(0.8f), strokePaint);
                strokePaint.setStrokeWidth(dp(0.75f));
                strokePaint.setColor(withAlpha(c2, 0.58f));
                c.drawCircle(cx, cy, Math.max(dp(2f), r - dp(2.3f)), strokePaint);
                fillPaint.setColor(rgba(255, 245, 219, 0.96f));
                for (int k = 0; k < 4; k++) {
                    double a = k * Math.PI * 0.5;
                    c.drawCircle(cx + (float) Math.cos(a) * (r + dp(0.5f)), cy + (float) Math.sin(a) * (r + dp(0.5f)), dp(0.95f), fillPaint);
                }
            } else if (th.button == AppTheme.ButtonStyle.YAMATO_HILT && isPlay) {
                // Authentic DMC 5 Yamato Tsuba (katana guard) medallion with gold rim, hitsu-ana slots & 4 cardinal diamonds
                int c2 = effAccent2(th);
                int gold = rgba(240, 207, 112, 0.94f);
                strokePaint.setStrokeWidth(dp(0.95f));
                strokePaint.setColor(withAlpha(c2, 0.65f));
                c.drawCircle(cx, cy, r + dp(1.6f), strokePaint);
                strokePaint.setStrokeWidth(dp(1.1f));
                strokePaint.setColor(gold);
                c.drawCircle(cx, cy, Math.max(dp(2f), r - dp(1.8f)), strokePaint);
                // Twin carved hitsu-ana guard slots
                float hix = r * 0.68f, hih = r * 0.30f;
                strokePaint.setStrokeWidth(dp(1.15f));
                strokePaint.setColor(withAlpha(acc, 0.84f));
                c.drawLine(cx - hix, cy - hih, cx - hix, cy + hih, strokePaint);
                c.drawLine(cx + hix, cy - hih, cx + hix, cy + hih, strokePaint);
                // 4 cardinal diamond guard studs (N/S gold, E/W silver)
                float ds = dp(1.35f);
                for (int k = 0; k < 4; k++) {
                    double a = k * Math.PI * 0.5;
                    float nx = cx + (float) Math.cos(a) * (r - dp(0.6f));
                    float ny = cy + (float) Math.sin(a) * (r - dp(0.6f));
                    int sc = (k % 2 == 0) ? gold : rgba(245, 252, 255, 0.96f);
                    drawTri(c, nx, ny - ds, nx + ds, ny, nx, ny + ds, sc);
                    drawTri(c, nx, ny - ds, nx, ny + ds, nx - ds, ny, sc);
                }
            } else if (th.button == AppTheme.ButtonStyle.DEVIL_TRIGGER && isPlay) {
                // Sculpted DSD Core Medallion: molten outer rim + silver inner ring + 4 cardinal rib notches
                int c2 = effAccent2(th);
                fillPaint.setColor(withAlpha(c2, 0.22f));
                c.drawCircle(cx, cy, r + dp(2.2f), fillPaint);
                strokePaint.setStrokeWidth(dp(0.8f));
                strokePaint.setColor(rgba(209, 214, 224, 0.64f));
                c.drawCircle(cx, cy, Math.max(dp(2f), r - dp(2.3f)), strokePaint);
                int rib = withAlpha(acc, 0.98f);
                drawTri(c, cx, cy - r - dp(1.0f), cx + dp(1.8f), cy - r + dp(1.7f), cx - dp(1.8f), cy - r + dp(1.7f), rib);
                drawTri(c, cx, cy + r + dp(1.0f), cx + dp(1.8f), cy + r - dp(1.7f), cx - dp(1.8f), cy + r - dp(1.7f), rib);
                drawTri(c, cx - r - dp(1.0f), cy, cx - r + dp(1.7f), cy - dp(1.8f), cx - r + dp(1.7f), cy + dp(1.8f), rib);
                drawTri(c, cx + r + dp(1.0f), cy, cx + r - dp(1.7f), cy - dp(1.8f), cx + r - dp(1.7f), cy + dp(1.8f), rib);
            } else if (th.button == AppTheme.ButtonStyle.SOFT_PILL) {
                // Catppuccin pastel top sheen + soft mauve play halo
                tmpRect.set(cx - r * 0.60f, cy - r * 0.70f, cx + r * 0.60f, cy - r * 0.10f);
                fillPaint.setColor(rgba(255, 255, 255, 0.20f));
                c.drawOval(tmpRect, fillPaint);
                if (isPlay) {
                    strokePaint.setStrokeWidth(dp(0.9f));
                    strokePaint.setColor(withAlpha(acc, 0.34f));
                    c.drawCircle(cx, cy, r + dp(1.3f), strokePaint);
                }
            }
        }

        fillPaint.setColor(fg);
        strokePaint.setColor(fg);
        strokePaint.setStrokeWidth(dp(1.25f));

        if ("PLAY".equals(kind)) {
            iconPath.reset();
            iconPath.moveTo(cx - dp(2.8f), cy - dp(4.5f));
            iconPath.lineTo(cx + dp(4.8f), cy);
            iconPath.lineTo(cx - dp(2.8f), cy + dp(4.5f));
            iconPath.close();
            c.drawPath(iconPath, fillPaint);
        } else if ("PAUSE".equals(kind)) {
            c.drawRoundRect(cx - dp(3.6f), cy - dp(4.4f), cx - dp(1.1f), cy + dp(4.4f), dp(0.8f), dp(0.8f), fillPaint);
            c.drawRoundRect(cx + dp(1.1f), cy - dp(4.4f), cx + dp(3.6f), cy + dp(4.4f), dp(0.8f), dp(0.8f), fillPaint);
        } else if ("PREV".equals(kind)) {
            c.drawRect(cx - dp(3.8f), cy - dp(3.4f), cx - dp(2.4f), cy + dp(3.4f), fillPaint);
            iconPath.reset();
            iconPath.moveTo(cx - dp(1.8f), cy);
            iconPath.lineTo(cx + dp(3.6f), cy - dp(3.4f));
            iconPath.lineTo(cx + dp(3.6f), cy + dp(3.4f));
            iconPath.close();
            c.drawPath(iconPath, fillPaint);
        } else if ("NEXT".equals(kind)) {
            iconPath.reset();
            iconPath.moveTo(cx - dp(3.6f), cy - dp(3.4f));
            iconPath.lineTo(cx + dp(1.8f), cy);
            iconPath.lineTo(cx - dp(3.6f), cy + dp(3.4f));
            iconPath.close();
            c.drawPath(iconPath, fillPaint);
            c.drawRect(cx + dp(2.4f), cy - dp(3.4f), cx + dp(3.8f), cy + dp(3.4f), fillPaint);
        } else if ("S".equals(kind)) {
            c.drawCircle(cx, cy, dp(2.3f), strokePaint);
            for (int i = 0; i < 6; i++) {
                double a = i * Math.PI / 3.0;
                c.drawLine(
                        cx + (float) Math.cos(a) * dp(3.2f),
                        cy + (float) Math.sin(a) * dp(3.2f),
                        cx + (float) Math.cos(a) * dp(4.6f),
                        cy + (float) Math.sin(a) * dp(4.6f),
                        strokePaint
                );
            }
        } else if ("G".equals(kind)) {
            // Classic ghost silhouette (dome top + 3-wave bottom skirt + two eyes)
            iconPath.reset();
            tmpRect.set(cx - dp(3.3f), cy - dp(4.0f), cx + dp(3.3f), cy + dp(2.6f));
            iconPath.arcTo(tmpRect, 180f, 180f, true);
            iconPath.lineTo(cx + dp(3.3f), cy + dp(3.8f));
            iconPath.lineTo(cx + dp(2.2f), cy + dp(2.6f));
            iconPath.lineTo(cx + dp(1.1f), cy + dp(3.8f));
            iconPath.lineTo(cx, cy + dp(2.6f));
            iconPath.lineTo(cx - dp(1.1f), cy + dp(3.8f));
            iconPath.lineTo(cx - dp(2.2f), cy + dp(2.6f));
            iconPath.lineTo(cx - dp(3.3f), cy + dp(3.8f));
            iconPath.close();
            fillPaint.setShader(null);
            fillPaint.setColor(withAlpha(fg, 0.22f));
            c.drawPath(iconPath, fillPaint);
            strokePaint.setShader(null);
            strokePaint.setStrokeWidth(dp(1.15f));
            strokePaint.setColor(fg);
            c.drawPath(iconPath, strokePaint);
            fillPaint.setColor(fg);
            c.drawCircle(cx - dp(1.15f), cy - dp(1.0f), dp(0.75f), fillPaint);
            c.drawCircle(cx + dp(1.15f), cy - dp(1.0f), dp(0.75f), fillPaint);
        }
    }

    void drawSpeakerIcon(Canvas c, float cx, float cy, boolean muted, AppTheme th) {
        final Paint fillPaint = ctx.fillPaint;
        final Paint strokePaint = ctx.strokePaint;
        final Path iconPath = ctx.iconPath;
        int fg = th.textMain;
        fillPaint.setShader(null);
        fillPaint.setColor(fg);
        strokePaint.setShader(null);
        strokePaint.setColor(fg);
        strokePaint.setStrokeWidth(dp(1.1f));

        c.drawRect(cx - dp(3.8f), cy - dp(1.6f), cx - dp(1.8f), cy + dp(1.6f), fillPaint);
        iconPath.reset();
        iconPath.moveTo(cx - dp(2.4f), cy);
        iconPath.lineTo(cx + dp(0.4f), cy - dp(3.2f));
        iconPath.lineTo(cx + dp(0.4f), cy + dp(3.2f));
        iconPath.close();
        c.drawPath(iconPath, fillPaint);

        if (muted) {
            c.drawLine(cx + dp(1.6f), cy - dp(1.8f), cx + dp(4.4f), cy + dp(1.8f), strokePaint);
            c.drawLine(cx + dp(4.4f), cy - dp(1.8f), cx + dp(1.6f), cy + dp(1.8f), strokePaint);
        } else {
            c.drawLine(cx + dp(2.0f), cy - dp(1.8f), cx + dp(2.7f), cy, strokePaint);
            c.drawLine(cx + dp(2.7f), cy, cx + dp(2.0f), cy + dp(1.8f), strokePaint);
        }
    }
}