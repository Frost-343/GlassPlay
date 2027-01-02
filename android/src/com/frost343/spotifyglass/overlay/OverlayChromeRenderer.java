package com.frost343.spotifyglass.overlay;

import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.LinearGradient;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.RectF;
import android.graphics.Shader;
import android.graphics.Typeface;
import android.media.AudioManager;
import android.os.SystemClock;
import android.text.TextPaint;

import com.frost343.spotifyglass.AppPrefs;
import com.frost343.spotifyglass.AppTheme;
import com.frost343.spotifyglass.LiquidGlassOverlayView.Mode;
import com.frost343.spotifyglass.MediaState;

import static com.frost343.spotifyglass.overlay.OverlayDrawUtils.*;

/**
 * Renders foreground overlay layouts: EDGE_TAB, PILL (with themed EQ, inline controls & mini bar),
 * CARD (header, marquee, progress bar, controls, volume), and HUD Toast.
 * Settings & Themes live in MainActivity to keep the floating overlay ultra-lightweight.
 */
public final class OverlayChromeRenderer {
    private final OverlayRenderContext ctx;
    private final OverlayProgressRenderer progressRenderer;
    private final OverlayArtworkRenderer artworkRenderer;
    private final OverlayControlsRenderer controlsRenderer;

    public OverlayChromeRenderer(OverlayRenderContext ctx) {
        this.ctx = ctx;
        this.progressRenderer = new OverlayProgressRenderer(ctx);
        this.artworkRenderer = new OverlayArtworkRenderer(ctx);
        this.controlsRenderer = new OverlayControlsRenderer(ctx);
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
    private void ensureTicker() { ctx.ensureTicker(); }

    private void drawArt(Canvas c, RectF rect, float radius, boolean isCircle, AppTheme th) {
        artworkRenderer.drawArt(c, rect, radius, isCircle, th);
    }

    private void drawMiniCircleBtn(Canvas c, RectF rect, boolean active, AppTheme th, String kind) {
        controlsRenderer.drawMiniCircleBtn(c, rect, active, th, kind);
    }

    private void drawSpeakerIcon(Canvas c, float cx, float cy, boolean muted, AppTheme th) {
        controlsRenderer.drawSpeakerIcon(c, cx, cy, muted, th);
    }

    private void drawSlider(Canvas c, RectF hit, float ratio, AppTheme th) {
        controlsRenderer.drawSlider(c, hit, ratio, th);
    }

    public void drawEdgeTab(Canvas c, float w, float h, AppTheme th) {
        final Paint fillPaint = ctx.fillPaint;
        final RectF tmpRect = ctx.tmpRect;
        final MediaState media = ctx.media;
        final long animStartMs = ctx.animStartMs;
        float pulse = media.playing
                ? (0.68f + 0.32f * (float) Math.sin((SystemClock.elapsedRealtime() - animStartMs) * 0.005))
                : 0.72f;
        int col = withAlpha(effAccent1(th), pulse);
        fillPaint.setShader(null);
        fillPaint.setColor(col);
        float bw = dp(2.4f);
        float bh = dp(22f);
        tmpRect.set((w - bw) * 0.5f, (h - bh) * 0.5f, (w + bw) * 0.5f, (h + bh) * 0.5f);
        c.drawRoundRect(tmpRect, bw * 0.5f, bw * 0.5f, fillPaint);
    }

    public void drawPill(Canvas c, float w, float h, AppTheme th) {
        final Paint fillPaint = ctx.fillPaint;
        final Paint strokePaint = ctx.strokePaint;
        final TextPaint textPaint = ctx.textPaint;
        final RectF tmpRect = ctx.tmpRect;
        final RectF rArt = ctx.rArt;
        final Path wavePath = ctx.wavePath;
        final MediaState media = ctx.media;
        final AppPrefs prefs = ctx.prefs;
        final boolean ghostMode = ctx.ghostMode;
        final long animStartMs = ctx.animStartMs;
        final int c1 = effAccent1(th);
        final int c2 = effAccent2(th);
        final boolean hasMiniBar = (media.connected && media.durationMs > 0L);
        final float contentCy = hasMiniBar ? (h * 0.5f - dp(0.9f)) : (h * 0.5f);

        boolean isTwinHair = (th.art == AppTheme.ArtStyle.TWIN_RIBBON || th.art == AppTheme.ArtStyle.TWIN_DRILLS);
        boolean isSideHair = (th.art == AppTheme.ArtStyle.SIDE_PONYTAIL);
        boolean isDrills = (th.art == AppTheme.ArtStyle.TWIN_DRILLS);
        float artSize = h - dp(isDrills ? 8.2f : ((isTwinHair || isSideHair) ? 7.2f : 6.0f));
        float artLeft = isDrills ? dp(6.8f) : (isTwinHair ? dp(5.5f) : (isSideHair ? dp(6.2f) : dp(3.0f)));
        float artTop = contentCy - artSize * 0.5f;
        rArt.set(artLeft, artTop, artLeft + artSize, artTop + artSize);
        boolean artCircle = (th.art != AppTheme.ArtStyle.ITEM_SLOT);
        float artR = artCircle ? (artSize * 0.5f) : 0f;
        drawArt(c, rArt, artR, artCircle, th);

        // Theme-specific Equalizer on right
        float eqW = (prefs.pillSize == AppPrefs.SIZE_NANO && prefs.pillControls && media.connected) ? dp(10.5f) : dp(13f);
        float eqRight = w - dp(prefs.pillSize == AppPrefs.SIZE_NANO ? 5.5f : 6.5f);
        float eqLeft = eqRight - eqW;
        float eqBottom = contentCy + dp(4.2f);
        float eqMidY = contentCy;
        int eqCol = withAlpha(c1, 0.98f);
        fillPaint.setShader(null);
        fillPaint.setColor(eqCol);
        double t = (SystemClock.elapsedRealtime() - animStartMs) * 0.001;
        switch (th.eq) {
            case BARS_5:
                for (int i = 0; i < 5; i++) {
                    float bh = media.playing
                            ? dp(2.2f + 7.2f * (0.5f + 0.5f * (float) Math.sin(t * (6.0 + i * 1.1) + i * 1.3)))
                            : dp(2.2f);
                    float bx = eqLeft + i * dp(2.6f);
                    tmpRect.set(bx, eqBottom - bh, bx + dp(1.6f), eqBottom);
                    c.drawRoundRect(tmpRect, dp(0.8f), dp(0.8f), fillPaint);
                }
                break;
            case BARS_4_FLAT:
                for (int i = 0; i < 4; i++) {
                    float bh = media.playing
                            ? dp(2.6f + 6.8f * (0.5f + 0.5f * (float) Math.sin(t * (5.8 + i * 0.9) + i * 1.5)))
                            : dp(2.6f);
                    float bx = eqLeft + i * dp(3.3f);
                    c.drawRect(bx, eqBottom - bh, bx + dp(2.0f), eqBottom, fillPaint);
                }
                break;
            case DOTS_3: {
                for (int i = 0; i < 3; i++) {
                    float lift = media.playing
                            ? dp(3.5f * (0.5f + 0.5f * (float) Math.sin(t * 6.5 + i * 1.4)))
                            : 0f;
                    float dx = eqLeft + dp(2f) + i * dp(4.3f);
                    float dy = eqBottom - dp(2.2f) - lift;
                    // Soft warm halo + bright dot + faint ghost reflection
                    fillPaint.setColor(withAlpha(c2, 0.28f));
                    c.drawCircle(dx, dy, dp(2.8f), fillPaint);
                    fillPaint.setColor(eqCol);
                    c.drawCircle(dx, dy, dp(1.75f), fillPaint);
                    fillPaint.setColor(withAlpha(eqCol, 0.28f));
                    c.drawCircle(dx, eqBottom - dp(0.7f), dp(0.95f), fillPaint);
                }
                break;
            }
            case THIN_LINES:
                for (int i = 0; i < 5; i++) {
                    float bh = media.playing
                            ? dp(2.4f + 7.2f * (0.5f + 0.5f * (float) Math.sin(t * (6.2 + i * 0.95) + i * 1.35)))
                            : dp(2.4f);
                    float bx = eqLeft + dp(0.4f) + i * dp(2.7f);
                    float by = eqBottom - bh;
                    fillPaint.setColor(withAlpha(eqCol, 0.78f));
                    c.drawRect(bx, by, bx + dp(1.0f), eqBottom, fillPaint);
                    fillPaint.setColor(Color.WHITE);
                    c.drawRect(bx, by, bx + dp(1.0f), by + dp(1.1f), fillPaint);
                }
                break;
            case HYPER_CAPSULES:
                for (int i = 0; i < 4; i++) {
                    float bh = media.playing
                            ? dp(3.0f + 6.5f * (0.5f + 0.5f * (float) Math.sin(t * (6.6 + i * 0.8) + i * 1.3)))
                            : dp(3.0f);
                    float bx = eqLeft + i * dp(3.3f);
                    tmpRect.set(bx, eqMidY - bh * 0.5f, bx + dp(2.0f), eqMidY + bh * 0.5f);
                    c.drawRoundRect(tmpRect, dp(1.0f), dp(1.0f), fillPaint);
                }
                break;
            case AERO_BARS:
                for (int i = 0; i < 4; i++) {
                    float bh = media.playing
                            ? dp(2.8f + 6.8f * (0.5f + 0.5f * (float) Math.sin(t * (6.2 + i * 0.9) + i * 1.4)))
                            : dp(2.8f);
                    float bx = eqLeft + i * dp(3.3f);
                    float by = eqBottom - bh;
                    fillPaint.setColor(eqCol);
                    tmpRect.set(bx, by, bx + dp(2.1f), eqBottom);
                    c.drawRoundRect(tmpRect, dp(0.7f), dp(0.7f), fillPaint);
                    fillPaint.setColor(rgba(255, 255, 255, 0.90f));
                    c.drawRect(bx, by, bx + dp(2.1f), by + dp(1.2f), fillPaint);
                }
                break;
            case WA_WAVE:
                for (int i = 0; i < 5; i++) {
                    float bh = media.playing
                            ? dp(2.2f + 7.2f * (0.5f + 0.5f * (float) Math.sin(t * (6.2 + i * 1.1) + i * 1.2)))
                            : dp(2.6f);
                    float bx = eqLeft + i * dp(2.6f);
                    tmpRect.set(bx, eqMidY - bh * 0.5f, bx + dp(1.6f), eqMidY + bh * 0.5f);
                    c.drawRoundRect(tmpRect, dp(0.8f), dp(0.8f), fillPaint);
                }
                break;
            case YT_BARS:
                for (int i = 0; i < 3; i++) {
                    float bh = media.playing
                            ? dp(2.6f + 7.2f * (0.5f + 0.5f * (float) Math.sin(t * (5.9 + i * 1.2) + i * 1.6)))
                            : dp(2.6f);
                    float bx = eqLeft + dp(1f) + i * dp(4f);
                    float by = eqBottom - bh;
                    fillPaint.setColor(eqCol);
                    tmpRect.set(bx, by, bx + dp(2.2f), eqBottom);
                    c.drawRoundRect(tmpRect, dp(0.9f), dp(0.9f), fillPaint);
                    fillPaint.setColor(rgba(255, 255, 255, 0.92f));
                    c.drawRect(bx, by, bx + dp(2.2f), by + dp(1.2f), fillPaint);
                }
                break;
            case SILVER_CHIMES: {
                for (int i = 0; i < 4; i++) {
                    float bh = media.playing
                            ? dp(2.2f + 6.0f * (0.5f + 0.5f * (float) Math.sin(t * (5.6 + i * 0.9) + i * 1.4)))
                            : dp(2.2f);
                    float bx = eqLeft + i * dp(3.3f);
                    float by = eqBottom - bh;
                    fillPaint.setColor(eqCol);
                    tmpRect.set(bx, by, bx + dp(1.5f), eqBottom);
                    c.drawRoundRect(tmpRect, dp(0.75f), dp(0.75f), fillPaint);
                    fillPaint.setColor(withAlpha(c2, 0.95f));
                    c.drawCircle(bx + dp(0.75f), by - dp(1.5f), dp(1.0f), fillPaint);
                }
                break;
            }
            case ZZZ_BLOCKS: {
                // 4 stacked segmented ZZZ Decibel LED blocks with floating orange peak caps
                float segH = dp(1.55f);
                float segStep = dp(2.35f);
                for (int i = 0; i < 4; i++) {
                    float lvl = media.playing
                            ? (0.5f + 0.5f * (float) Math.sin(t * (6.8 + i * 1.1) + i * 1.5))
                            : 0.15f;
                    float bh = dp(2.4f + 7.2f * lvl);
                    float bx = eqLeft + i * dp(3.3f);
                    int segs = Math.max(1, (int) Math.ceil(bh / segStep));
                    fillPaint.setColor(eqCol);
                    for (int s = 0; s < segs; s++) {
                        float sy = eqBottom - (s + 1) * segStep + (segStep - segH);
                        if (sy < eqBottom - dp(10.5f)) break;
                        c.drawRect(bx, sy, bx + dp(2.3f), sy + segH, fillPaint);
                    }
                    if (lvl > 0.65f) {
                        float py = Math.max(eqBottom - dp(10.8f), eqBottom - bh - dp(1.6f));
                        fillPaint.setColor(withAlpha(c2, 0.98f));
                        c.drawRect(bx, py, bx + dp(2.3f), py + segH, fillPaint);
                    }
                }
                break;
            }
            case STARLIGHT_SPIKES: {
                for (int i = 0; i < 5; i++) {
                    float bh = media.playing
                            ? dp(2.2f + 7.4f * (0.5f + 0.5f * (float) Math.sin(t * (6.0 + i * 1.0) + i * 1.3)))
                            : dp(2.4f);
                    float bx = eqLeft + i * dp(2.6f);
                    fillPaint.setColor((i % 2 == 0) ? eqCol : withAlpha(c2, 0.92f));
                    tmpRect.set(bx, eqMidY - bh * 0.5f, bx + dp(1.4f), eqMidY + bh * 0.5f);
                    c.drawRoundRect(tmpRect, dp(0.7f), dp(0.7f), fillPaint);
                }
                break;
            }
            case DISCORD_VOICE: {
                fillPaint.setColor(withAlpha(c2, 0.96f));
                for (int i = 0; i < 4; i++) {
                    float bh = media.playing
                            ? dp(2.8f + 6.6f * (0.5f + 0.5f * (float) Math.sin(t * (6.4 + i * 0.8) + i * 1.3)))
                            : dp(2.8f);
                    float bx = eqLeft + i * dp(3.3f);
                    tmpRect.set(bx, eqMidY - bh * 0.5f, bx + dp(1.9f), eqMidY + bh * 0.5f);
                    c.drawRoundRect(tmpRect, dp(0.95f), dp(0.95f), fillPaint);
                }
                break;
            }
            case PIXEL_BARS: {
                int emerCol = rgba(77, 212, 140, 0.96f);
                int offCol = rgba(36, 46, 41, 0.35f);
                int segs = 5;
                float blk = dp(1.5f);
                float gap = dp(0.6f);
                for (int col = 0; col < 4; col++) {
                    int lvl = media.playing
                            ? Math.max(1, Math.round(1f + 4f * (0.5f + 0.5f * (float) Math.sin(t * (5.9 + col * 1.2) + col * 1.6))))
                            : 1;
                    float bx = eqLeft + col * dp(3.3f);
                    for (int s = 0; s < segs; s++) {
                        float by = eqBottom - (s + 1) * (blk + gap) + gap;
                        if (s < lvl) {
                            fillPaint.setColor(s >= 3 ? withAlpha(c2, 0.98f) : (s == 2 ? emerCol : eqCol));
                        } else {
                            fillPaint.setColor(offCol);
                        }
                        c.drawRect(bx, by, bx + dp(2.0f), by + blk, fillPaint);
                    }
                }
                break;
            }
            case MOOD_BARS: {
                for (int i = 0; i < 4; i++) {
                    float bh = media.playing
                            ? dp(2.8f + 6.6f * (0.5f + 0.5f * (float) Math.sin(t * (6.2 + i * 0.9) + i * 1.4)))
                            : dp(2.8f);
                    float bx = eqLeft + i * dp(3.3f);
                    fillPaint.setColor((i % 2 == 0) ? eqCol : withAlpha(c2, 0.92f));
                    tmpRect.set(bx, eqMidY - bh * 0.5f, bx + dp(2.1f), eqMidY + bh * 0.5f);
                    c.drawRoundRect(tmpRect, dp(1.05f), dp(1.05f), fillPaint);
                }
                break;
            }
            case MYTHIC_BLADES: {
                int[] bladeCols = new int[]{eqCol, withAlpha(c2, 0.96f), rgba(156, 61, 255, 0.96f), rgba(255, 120, 41, 0.96f)};
                for (int i = 0; i < 4; i++) {
                    float bh = media.playing
                            ? dp(3.2f + 7.4f * (0.5f + 0.5f * (float) Math.sin(t * (6.4 + i * 1.0) + i * 1.35)))
                            : dp(3.2f);
                    float bx = eqLeft + i * dp(3.3f);
                    float mid = bx + dp(1.1f);
                    float half = bh * 0.5f;
                    int col = bladeCols[i];
                    drawTri(c, mid, eqMidY - half, bx, eqMidY, mid, eqMidY + half, col);
                    drawTri(c, mid, eqMidY - half, mid, eqMidY + half, bx + dp(2.2f), eqMidY, col);
                    fillPaint.setColor(rgba(255, 255, 255, 0.86f));
                    c.drawCircle(mid, eqMidY, dp(0.58f), fillPaint);
                }
                break;
            }
            case RADAR_PING: {
                strokePaint.setShader(null);
                strokePaint.setStrokeWidth(dp(0.8f));
                strokePaint.setColor(withAlpha(c2, 0.48f));
                c.drawLine(eqLeft, eqBottom + dp(0.5f), eqLeft + dp(12.2f), eqBottom + dp(0.5f), strokePaint);
                for (int i = 0; i < 4; i++) {
                    float bh = media.playing
                            ? dp(2.4f + 6.8f * (0.5f + 0.5f * (float) Math.sin(t * (6.2 + i * 1.0) + i * 1.5)))
                            : dp(2.4f);
                    float bx = eqLeft + i * dp(3.3f);
                    float by = eqBottom - bh;
                    fillPaint.setColor(withAlpha(c2, 0.94f));
                    c.drawRect(bx, by, bx + dp(1.8f), eqBottom, fillPaint);
                    fillPaint.setColor(eqCol);
                    c.drawRect(bx, by, bx + dp(1.8f), by + dp(1.1f), fillPaint);
                }
                break;
            }
            case VU_METER: {
                int segs = 5;
                float segH = dp(1.4f);
                float segGap = dp(0.75f);
                for (int col = 0; col < 3; col++) {
                    int lvl = media.playing
                            ? Math.round(1f + 4f * (0.5f + 0.5f * (float) Math.sin(t * (5.8 + col * 1.4) + col * 1.9)))
                            : 1;
                    float bx = eqLeft + dp(0.5f) + col * dp(4.2f);
                    for (int s = 0; s < segs; s++) {
                        float by = eqBottom - (s + 1) * (segH + segGap) + segGap;
                        if (s < lvl) {
                            if (s == segs - 1) {
                                fillPaint.setColor(rgba(235, 70, 42, 0.98f));
                            } else if (s == segs - 2) {
                                fillPaint.setColor(rgba(250, 198, 86, 0.98f));
                            } else {
                                fillPaint.setColor(withAlpha(effAccent1(th), 0.96f));
                            }
                        } else {
                            fillPaint.setColor(rgba(232, 168, 72, 0.16f));
                        }
                        c.drawRect(bx, by, bx + dp(2.9f), by + segH, fillPaint);
                    }
                }
                break;
            }
            case MIKU_BARS: {
                // 5 teal Vocaloid LED bars with vivid magenta floating peak caps
                for (int i = 0; i < 5; i++) {
                    float lvl = media.playing
                            ? (0.5f + 0.5f * (float) Math.sin(t * (6.4 + i * 1.05) + i * 1.35))
                            : 0.14f;
                    float bh = dp(2.2f + 6.8f * lvl);
                    float bx = eqLeft + i * dp(2.45f);
                    float by = eqBottom - bh;
                    fillPaint.setColor(eqCol);
                    tmpRect.set(bx, by, bx + dp(1.55f), eqBottom);
                    c.drawRoundRect(tmpRect, dp(0.75f), dp(0.75f), fillPaint);
                    fillPaint.setColor(withAlpha(c2, 0.98f));
                    c.drawRect(bx, by - dp(1.4f), bx + dp(1.55f), by - dp(0.3f), fillPaint);
                }
                break;
            }
            case TETO_DRILLS: {
                // 4 tapered crimson drill-cone spikes with brass-gold peak caps
                for (int i = 0; i < 4; i++) {
                    float lvl = media.playing
                            ? (0.5f + 0.5f * (float) Math.sin(t * (6.2 + i * 1.15) + i * 1.45))
                            : 0.16f;
                    float bh = dp(2.8f + 6.8f * lvl);
                    float bx = eqLeft + i * dp(3.2f);
                    float mid = bx + dp(1.25f);
                    float by = eqBottom - bh;
                    drawTri(c, bx, eqBottom, mid, by, bx + dp(2.5f), eqBottom, withAlpha(lerpColor(c1, c2, lvl * 0.35f), 0.96f));
                    fillPaint.setColor(withAlpha(c2, 0.98f));
                    c.drawCircle(mid, by - dp(0.8f), dp(0.85f), fillPaint);
                }
                break;
            }
            case NERU_SIGNAL: {
                // 5 stepped retro Keitai LCD signal bars (yellow + amber cap)
                for (int i = 0; i < 5; i++) {
                    float lvl = media.playing
                            ? (0.5f + 0.5f * (float) Math.sin(t * (6.6 + i * 0.95) + i * 1.3))
                            : (0.18f + i * 0.14f);
                    float bh = dp(2.2f + 6.8f * lvl);
                    float bx = eqLeft + i * dp(2.5f);
                    float by = eqBottom - bh;
                    fillPaint.setColor(withAlpha(c1, 0.96f));
                    c.drawRect(bx, by, bx + dp(1.6f), eqBottom, fillPaint);
                    fillPaint.setColor(withAlpha(c2, 0.98f));
                    c.drawRect(bx, by - dp(1.2f), bx + dp(1.6f), by - dp(0.25f), fillPaint);
                }
                break;
            }
            case MIRAGE_BLADES: {
                // DMC 5 Vergil: 5 razor-thin spectral cyan/violet summoned Mirage Blades with diamond peaks
                for (int i = 0; i < 5; i++) {
                    float lvl = media.playing
                            ? (0.5f + 0.5f * (float) Math.sin(t * (6.8 + i * 1.1) + i * 1.5))
                            : 0.20f;
                    float bh = dp(2.8f + 6.8f * lvl);
                    float bx = eqLeft + i * dp(2.5f);
                    float mid = bx + dp(0.85f);
                    float by = eqBottom - bh;
                    int bCol = (i % 2 == 0) ? withAlpha(c1, 0.96f) : withAlpha(c2, 0.95f);
                    drawTri(c, bx, eqBottom, mid, by, bx + dp(1.7f), eqBottom, bCol);
                    fillPaint.setColor(rgba(245, 252, 255, 0.96f));
                    c.drawRect(mid - dp(0.35f), by + dp(0.8f), mid + dp(0.35f), eqBottom, fillPaint);
                    float pd = dp(1.05f);
                    drawTri(c, mid, by - pd - dp(0.8f), mid + pd * 0.7f, by - dp(0.8f), mid, by + pd - dp(0.8f), withAlpha(c2, 0.98f));
                    drawTri(c, mid, by - pd - dp(0.8f), mid, by + pd - dp(0.8f), mid - pd * 0.7f, by - dp(0.8f), withAlpha(c2, 0.98f));
                }
                break;
            }
            case HELLFIRE_BARS: {
                // DMC 5 Dante: 4 crimson-to-molten-gold hellfire flame spears with bright gold core & ember peaks
                for (int i = 0; i < 4; i++) {
                    float lvl = media.playing
                            ? (0.5f + 0.5f * (float) Math.sin(t * (6.5 + i * 1.2) + i * 1.4))
                            : 0.18f;
                    float bh = dp(2.8f + 7.0f * lvl);
                    float bx = eqLeft + i * dp(3.2f);
                    float mid = bx + dp(1.25f);
                    float by = eqBottom - bh;
                    drawTri(c, bx, eqBottom, mid, by, bx + dp(2.5f), eqBottom, withAlpha(lerpColor(c1, c2, lvl * 0.85f), 0.96f));
                    drawTri(c, bx + dp(0.6f), eqBottom, mid, eqBottom - bh * 0.58f, bx + dp(1.9f), eqBottom, rgba(255, 230, 143, 0.90f));
                    float pd = dp(1.0f);
                    drawTri(c, mid, by - pd - dp(0.7f), mid + pd * 0.75f, by - dp(0.7f), mid, by + pd - dp(0.7f), rgba(255, 242, 199, 0.98f));
                    drawTri(c, mid, by - pd - dp(0.7f), mid, by + pd - dp(0.7f), mid - pd * 0.75f, by - dp(0.7f), rgba(255, 242, 199, 0.98f));
                }
                break;
            }
            default: // BARS_3
                for (int i = 0; i < 3; i++) {
                    float bh = media.playing
                            ? dp(2.8f + 6.5f * (0.5f + 0.5f * (float) Math.sin(t * (5.6 + i * 1.1) + i * 1.8)))
                            : dp(2.6f);
                    float bx = eqLeft + dp(1f) + i * dp(4f);
                    tmpRect.set(bx, eqBottom - bh, bx + dp(2.2f), eqBottom);
                    c.drawRoundRect(tmpRect, dp(1.1f), dp(1.1f), fillPaint);
                }
                break;
        }

        // Inline clickable Play/Pause & Next buttons on ALL 4 Pill sizes when enabled
        float controlsLeft = eqLeft;
        if (prefs.pillControls && media.connected) {
            float btnSz;
            float btnGap;
            if (prefs.pillSize == AppPrefs.SIZE_NANO) {
                btnSz = dp(14.5f);
                btnGap = dp(2.0f);
            } else if (prefs.pillSize == AppPrefs.SIZE_MINI) {
                btnSz = dp(16.5f);
                btnGap = dp(2.5f);
            } else if (prefs.pillSize == AppPrefs.SIZE_LARGE) {
                btnSz = dp(20.0f);
                btnGap = dp(3.5f);
            } else {
                btnSz = dp(18.5f);
                btnGap = dp(3.0f);
            }
            float nextRight = eqLeft - dp(3.5f);
            float nextLeft = nextRight - btnSz;
            float playRight = nextLeft - btnGap;
            float playLeft = playRight - btnSz;
            float btnTop = contentCy - btnSz * 0.5f;
            ctx.rPillPlay.set(playLeft, btnTop, playRight, btnTop + btnSz);
            ctx.rPillNext.set(nextLeft, btnTop, nextRight, btnTop + btnSz);
            controlsRenderer.drawPillInlineBtn(c, ctx.rPillPlay, th, media.playing ? "PAUSE" : "PLAY");
            controlsRenderer.drawPillInlineBtn(c, ctx.rPillNext, th, "NEXT");
            controlsLeft = playLeft;
        } else {
            ctx.rPillPlay.setEmpty();
            ctx.rPillNext.setEmpty();
        }

        // Single-line compact scrolling title
        float textLeft = rArt.right + dp(isDrills ? 8.5f : (isTwinHair ? 7.5f : 5.5f));
        float textRight = controlsLeft - dp(3.5f);
        if (ghostMode) {
            fillPaint.setColor(Color.rgb(251, 191, 36));
            c.drawCircle(textRight - dp(2f), contentCy, dp(2.1f), fillPaint);
            textRight -= dp(5.5f);
        }
        String label;
        if (media.connected && !media.title.isEmpty()) {
            label = media.artist.isEmpty() ? media.title : (media.title + " - " + media.artist);
        } else {
            label = "GlassPlay";
        }
        textPaint.setTypeface(tfBold(th));
        textPaint.setTextSize(textDp(th, prefs.pillSize == AppPrefs.SIZE_NANO ? 9.2f
                : ((prefs.pillSize == AppPrefs.SIZE_NORMAL || prefs.pillSize == AppPrefs.SIZE_LARGE) ? 11.2f : 10.2f)));
        textPaint.setColor(th.textMain);
        textPaint.setTextAlign(Paint.Align.LEFT);

        Paint.FontMetrics fm = textPaint.getFontMetrics();
        float baseY = contentCy - (fm.ascent + fm.descent) * 0.5f;
        if (textRight > textLeft + dp(8f)) {
            drawMarqueeText(c, label, textLeft, textRight, dp(1f), h - dp(3.5f), baseY, !th.isLight);
        }

        // Themed bottom hairline mini progress bar across ALL 4 Pill sizes
        if (hasMiniBar) {
            long pos = media.extrapolatedPositionMs();
            float ratio = clamp01(pos / (float) media.durationMs);
            float barL = Math.max(dp(10f), rArt.right + (isDrills ? dp(7.0f) : (isTwinHair ? dp(5.5f) : dp(3.0f))));
            float barR = w - Math.max(dp(10f), dp(th.pillRadiusDp * 0.52f));
            progressRenderer.drawPillMiniProgress(c, barL, barR, h - dp(2.2f), th, c1, c2, ratio);
        }
    }

    public void drawCard(Canvas c, float w, float h, AppTheme th) {
        final Paint fillPaint = ctx.fillPaint;
        final Paint strokePaint = ctx.strokePaint;
        final TextPaint textPaint = ctx.textPaint;
        final RectF tmpRect = ctx.tmpRect;
        final RectF rArt = ctx.rArt;
        final RectF rTitle = ctx.rTitle;
        final RectF rGhost = ctx.rGhost;
        final RectF rSettings = ctx.rSettings;
        final RectF rProgress = ctx.rProgress;
        final RectF rOpenSpotify = ctx.rOpenSpotify;
        final RectF rPrev = ctx.rPrev;
        final RectF rPlay = ctx.rPlay;
        final RectF rNext = ctx.rNext;
        final RectF rMute = ctx.rMute;
        final RectF rVolume = ctx.rVolume;
        final MediaState media = ctx.media;
        final AppPrefs prefs = ctx.prefs;
        final Mode mode = ctx.mode;
        final boolean ghostMode = ctx.ghostMode;
        final AudioManager audioManager = ctx.audioManager;
        int c1 = effAccent1(th);
        int c2 = effAccent2(th);

        final float artSize = ctx.cardArtSizePx();
        final float pLeft = ctx.cardPlaqueLeftPx(th);
        final float pTop = ctx.cardPlaqueTopPx();
        final float pBot = ctx.cardPlaqueBottomPx();
        final float dTop = ctx.cardDockTopPx();
        final float dBot = ctx.cardDockBottomPx();
        final float dockCy = (dTop + dBot) * 0.5f;

        // Cover Art (responsive 38..52dp styled per theme, side-framed |[Carátula]| for hair styles)
        float artLeft;
        float effArtSize = artSize;
        if (th.art == AppTheme.ArtStyle.TWIN_DRILLS) {
            effArtSize = artSize * 0.88f;
            artLeft = dp(14.5f);
        } else if (th.art == AppTheme.ArtStyle.TWIN_RIBBON) {
            artLeft = dp(12.5f);
        } else if (th.art == AppTheme.ArtStyle.SIDE_PONYTAIL) {
            effArtSize = artSize * 0.94f;
            artLeft = dp(13.5f);
        } else {
            artLeft = dp(10f);
        }
        float artTopCard = pTop + (artSize - effArtSize) * 0.5f;
        rArt.set(artLeft, artTopCard, artLeft + effArtSize, artTopCard + effArtSize);
        boolean artCircle = (th.art == AppTheme.ArtStyle.CIRCLE
                || th.art == AppTheme.ArtStyle.WA_AVATAR
                || th.art == AppTheme.ArtStyle.POCKET_WATCH
                || th.art == AppTheme.ArtStyle.DISCORD_AVATAR);
        float artR;
        switch (th.art) {
            case CIRCLE:
            case WA_AVATAR:
            case POCKET_WATCH:
            case DISCORD_AVATAR:
                artR = rArt.width() * 0.5f;
                break;
            case VINYL:
            case FRAMED:
            case CASSETTE_REEL:
                artR = dp(4.0f);
                break;
            case NEON_FRAME:
                artR = dp(3f);
                break;
            case HYPER_SQUIRCLE:
                artR = dp(12.5f);
                break;
            case AERO_JEWEL:
                artR = dp(5f);
                break;
            case YT_DISC:
            case STELLAR_ORB:
                artR = dp(6f);
                break;
            case ZZZ_TAPE:
                artR = dp(4.5f);
                break;
            case ITEM_SLOT:
                artR = 0f;
                break;
            case TAC_RETICLE:
                artR = dp(2.5f);
                break;
            case CRYSTAL_PORTRAIT:
            case TWIN_RIBBON:
            case TWIN_DRILLS:
            case SIDE_PONYTAIL:
                artR = dp(8f);
                break;
            case YAMATO_SLASH:
                artR = dp(4.5f);
                break;
            case DEVIL_CREST:
                artR = dp(6f);
                break;
            case HERO_FRAME:
                artR = dp(5.5f);
                break;
            default:
                artR = dp(9f);
                break;
        }
        drawArt(c, rArt, artR, artCircle, th);

        // Top-right mini action buttons (Ghost & Open App Settings)
        rGhost.set(w - dp(54f), pTop, w - dp(34f), pTop + dp(20f));
        rSettings.set(w - dp(30f), pTop, w - dp(10f), pTop + dp(20f));
        drawMiniCircleBtn(c, rGhost, ghostMode, th, "G");
        drawMiniCircleBtn(c, rSettings, false, th, "S");

        // Title & Artist (vertically centered inside Row 1 plaque; safe right/left insets prevent badge overlap!)
        float leftExtra = (th.bg == AppTheme.BgStyle.YAMATO_RIFT || th.bg == AppTheme.BgStyle.REBELLION_HELL
                || th.bg == AppTheme.BgStyle.VOCALOID_STAGE) ? dp(1.8f) : 0f;
        float tx = pLeft + dp(4.5f) + leftExtra;
        float tr = rGhost.left - dp(6f);
        float titleRightPad = 0f;
        float artistRightPad = 0f;
        if (th.bg == AppTheme.BgStyle.REBELLION_HELL) {
            titleRightPad = dp(33f);
            artistRightPad = dp(6f);
        } else if (th.bg == AppTheme.BgStyle.YAMATO_RIFT) {
            titleRightPad = dp(41f);
            artistRightPad = dp(4f);
        } else if (th.bg == AppTheme.BgStyle.VOCALOID_STAGE) {
            titleRightPad = dp(17f);
            artistRightPad = dp(20f);
        } else if (th.bg == AppTheme.BgStyle.CHIMERA_STAGE) {
            titleRightPad = dp(22f);
            artistRightPad = dp(19f);
        } else if (th.bg == AppTheme.BgStyle.NERU_PHONE) {
            titleRightPad = dp(18f);
            artistRightPad = dp(18f);
        } else if (th.bg == AppTheme.BgStyle.MYTHIC_CREST) {
            titleRightPad = dp(27f);
        } else if (th.bg == AppTheme.BgStyle.ZZZ_STREET) {
            titleRightPad = dp(14f);
        } else if (th.bg == AppTheme.BgStyle.LIFE_HUD) {
            titleRightPad = dp(12f);
        }
        float titleRight = Math.max(tx + dp(24f), tr - titleRightPad);
        float artistRight = Math.max(tx + dp(24f), tr - artistRightPad);
        float plaqueCy = (pTop + pBot) * 0.5f;
        rTitle.set(tx, pTop, tr, pBot);

        String title = (media.connected && !media.title.isEmpty()) ? media.title : "Sin reproducción";
        String artist = media.connected
                ? (!media.artist.isEmpty() ? media.artist : (!media.playerLabel.isEmpty() ? media.playerLabel : "Música"))
                : "Abre tu música";

        textPaint.setTypeface(tfBold(th));
        textPaint.setTextSize(textDp(th, 12f));
        textPaint.setColor(th.textMain);
        textPaint.setTextAlign(Paint.Align.LEFT);
        drawMarqueeText(c, title, tx, titleRight, pTop, plaqueCy + dp(2f), plaqueCy - dp(2.5f), !th.isLight);

        textPaint.setTypeface(tfRegular(th));
        textPaint.setTextSize(textDp(th, 9.8f));
        textPaint.setColor(th.textSub);
        drawMarqueeText(c, artist, tx, artistRight, plaqueCy - dp(1f), pBot, plaqueCy + dp(11f), false);

        // Theme-specific Progress Bar (vertically centered between Row 1 plaque & Row 3 dock)
        float rcy = ctx.cardProgressCenterYPx();
        rProgress.set(dp(10f), rcy - dp(6.5f), w - dp(10f), rcy + dp(6.5f));
        long pos = media.extrapolatedPositionMs();
        long dur = media.durationMs;
        float ratio = dur > 0L ? clamp01(pos / (float) dur) : 0f;
        fillPaint.setShader(null);
        strokePaint.setShader(null);

        progressRenderer.drawProgressBar(c, th, c1, c2, ratio, rcy);

        textPaint.setTypeface(tfRegular(th));
        textPaint.setTextSize(textDp(th, 8.2f));
        textPaint.setColor(th.textMuted);
        textPaint.setTextAlign(Paint.Align.LEFT);
        float tsY = Math.min(dTop - dp(3.0f), rcy + dp(11.0f));
        c.drawText(formatTime(pos), rProgress.left, tsY, textPaint);
        textPaint.setTextAlign(Paint.Align.RIGHT);
        c.drawText(formatTime(dur), rProgress.right, tsY, textPaint);

        // Controls row (exact vertical center dockCy, symmetric 6dp margins inside dock [6..w-6])
        if (media.connected) {
            rPrev.set(dp(12f), dockCy - dp(11.5f), dp(35f), dockCy + dp(11.5f));
            rPlay.set(dp(40f), dockCy - dp(13.5f), dp(67f), dockCy + dp(13.5f));
            rNext.set(dp(72f), dockCy - dp(11.5f), dp(95f), dockCy + dp(11.5f));
            drawMiniCircleBtn(c, rPrev, false, th, "PREV");
            drawMiniCircleBtn(c, rPlay, true, th, media.playing ? "PAUSE" : "PLAY");
            drawMiniCircleBtn(c, rNext, false, th, "NEXT");
        } else {
            rOpenSpotify.set(dp(12f), dockCy - dp(11f), dp(96f), dockCy + dp(11f));
            fillPaint.setShader(null);
            fillPaint.setColor(withAlpha(c1, 0.36f));
            c.drawRoundRect(rOpenSpotify, dp(th.chipRadiusDp), dp(th.chipRadiusDp), fillPaint);
            strokePaint.setShader(null);
            strokePaint.setStrokeWidth(dp(0.9f));
            strokePaint.setColor(withAlpha(c1, 0.85f));
            c.drawRoundRect(rOpenSpotify, dp(th.chipRadiusDp), dp(th.chipRadiusDp), strokePaint);
            textPaint.setTypeface(tfBold(th));
            textPaint.setTextSize(textDp(th, 9.2f));
            textPaint.setColor(Color.WHITE);
            textPaint.setTextAlign(Paint.Align.CENTER);
            Paint.FontMetrics ofm = textPaint.getFontMetrics();
            c.drawText("Abrir música", rOpenSpotify.centerX(), rOpenSpotify.centerY() - (ofm.ascent + ofm.descent) * 0.5f, textPaint);
        }

        // Volume capsule (STREAM_MUSIC, centered at dockCy & stretching with card width)
        float capLeft = dp(102f);
        float capRight = w - dp(12f);
        float capR = dp(th.capsuleRadiusDp);
        tmpRect.set(capLeft, dockCy - dp(11.5f), capRight, dockCy + dp(11.5f));
        fillPaint.setShader(null);
        fillPaint.setColor(surfaceWithOp(ctx.effSurfaceBg(th), prefs.opacity));
        c.drawRoundRect(tmpRect, capR, capR, fillPaint);
        strokePaint.setShader(null);
        strokePaint.setStrokeWidth(dp(0.8f));
        strokePaint.setColor(ctx.effSurfaceBd(th));
        c.drawRoundRect(tmpRect, capR, capR, strokePaint);

        rMute.set(capLeft + dp(2f), dockCy - dp(11f), capLeft + dp(22f), dockCy + dp(11f));
        rVolume.set(capLeft + dp(24f), dockCy - dp(11.5f), capRight - dp(29f), dockCy + dp(11.5f));
        int curV = audioManager != null ? audioManager.getStreamVolume(AudioManager.STREAM_MUSIC) : 0;
        int maxV = audioManager != null ? Math.max(1, audioManager.getStreamMaxVolume(AudioManager.STREAM_MUSIC)) : 1;
        float vRatio = clamp01(curV / (float) maxV);

        drawSpeakerIcon(c, rMute.centerX(), rMute.centerY(), curV == 0, th);
        drawSlider(c, rVolume, vRatio, th);

        textPaint.setTypeface(tfRegular(th));
        textPaint.setTextSize(textDp(th, 8.2f));
        textPaint.setColor(th.textSub);
        textPaint.setTextAlign(Paint.Align.RIGHT);
        Paint.FontMetrics vfm = textPaint.getFontMetrics();
        c.drawText(Math.round(vRatio * 100f) + "%", capRight - dp(7f), dockCy - (vfm.ascent + vfm.descent) * 0.5f, textPaint);

        // Subtle bottom-right resize grip cue (drag width/height/diagonal; double-tap to reset)
        ctx.rResizeCorner.set(w - dp(18f), h - dp(18f), w, h);
        strokePaint.setShader(null);
        strokePaint.setStrokeWidth(dp(1.0f));
        strokePaint.setColor(withAlpha(c1, 0.44f));
        float grPad = dp(4.5f);
        c.drawLine(w - grPad - dp(5.5f), h - grPad, w - grPad, h - grPad - dp(5.5f), strokePaint);
        c.drawLine(w - grPad - dp(2.4f), h - grPad, w - grPad, h - grPad - dp(2.4f), strokePaint);
    }

    private void drawMarqueeText(Canvas c, String text, float left, float right, float clipTop, float clipBottom, float baseY, boolean dropShadow) {
        float availW = Math.max(10f, right - left);
        final TextPaint textPaint = ctx.textPaint;
        float textW = textPaint.measureText(text);
        if (textW <= availW) {
            if (dropShadow) {
                int mainCol = textPaint.getColor();
                textPaint.setColor(rgba(0, 0, 0, 0.48f));
                c.drawText(text, left, baseY + dp(0.75f), textPaint);
                textPaint.setColor(mainCol);
            }
            c.drawText(text, left, baseY, textPaint);
            return;
        }
        ctx.marqueeNeeded = true;
        ensureTicker();

        float overflow = textW - availW + dp(4f);
        float pauseInit = 1300f;
        float pauseEnd = 1100f;
        float pauseRestart = 10000f;
        float travelMs = Math.max(1600f, (overflow / dp(24f)) * 1000f);
        float totalCycle = pauseInit + travelMs + pauseEnd + travelMs + pauseRestart;
        float elapsed = (SystemClock.elapsedRealtime() - ctx.marqueeStartMs) % totalCycle;

        float frac;
        if (elapsed < pauseInit) {
            frac = 0f;
        } else if (elapsed < pauseInit + travelMs) {
            float u = (elapsed - pauseInit) / travelMs;
            frac = u * u * (3f - 2f * u); // smoothstep
            ctx.marqueeScrollingNow = true;
        } else if (elapsed < pauseInit + travelMs + pauseEnd) {
            frac = 1f;
        } else if (elapsed < pauseInit + travelMs + pauseEnd + travelMs) {
            float u = (elapsed - pauseInit - travelMs - pauseEnd) / travelMs;
            frac = 1f - (u * u * (3f - 2f * u)); // smoothstep back
            ctx.marqueeScrollingNow = true;
        } else {
            frac = 0f; // 10s rest before restarting
        }

        int sc = c.save();
        c.clipRect(left, clipTop, right, clipBottom);
        float dx = left - overflow * frac;
        if (dropShadow) {
            int mainCol = textPaint.getColor();
            textPaint.setColor(rgba(0, 0, 0, 0.48f));
            c.drawText(text, dx, baseY + dp(0.75f), textPaint);
            textPaint.setColor(mainCol);
        }
        c.drawText(text, dx, baseY, textPaint);
        c.restoreToCount(sc);
    }

    public void drawToast(Canvas c, float w, float h, AppTheme th) {
        final Paint fillPaint = ctx.fillPaint;
        final Paint strokePaint = ctx.strokePaint;
        final TextPaint textPaint = ctx.textPaint;
        final RectF tmpRect = ctx.tmpRect;
        final AppPrefs prefs = ctx.prefs;
        final Mode mode = ctx.mode;
        final AudioManager audioManager = ctx.audioManager;
        final String toastText = ctx.toastText;
        final long toastStartMs = ctx.toastStartMs;
        long age = SystemClock.elapsedRealtime() - toastStartMs;
        float alpha = age < 120L ? age / 120f : (age > 920L ? clamp01((1200f - age) / 280f) : 1f);
        float ease = alpha * alpha * (3f - 2f * alpha);
        float dy = (1f - ease) * dp(4f);
        boolean isVol = toastText.startsWith("Vol ") || "Silencio".equals(toastText);

        textPaint.setTypeface(tfBold(th));
        textPaint.setTextSize(textDp(th, 8.6f));
        float thPx = isVol ? dp(19f) : dp(16.5f);
        float tw = Math.min(w - dp(12f), Math.max(dp(48f), textPaint.measureText(toastText) + dp(22f)));
        float x = (w - tw) * 0.5f;
        float y = (mode == Mode.PILL) ? ((h - thPx) * 0.5f + dy * 0.4f) : (dp(56f) + dy);
        float rad = Math.min(dp(th.chipRadiusDp), thPx * 0.5f);
        int c1 = effAccent1(th);

        // Soft drop shadow
        tmpRect.set(x - dp(1.2f), y + dp(1.2f), x + tw + dp(1.2f), y + thPx + dp(1.2f));
        fillPaint.setShader(null);
        fillPaint.setColor(rgba(0, 0, 0, 0.40f * alpha));
        c.drawRoundRect(tmpRect, rad + dp(0.8f), rad + dp(0.8f), fillPaint);

        // High-opacity themed background + subtle accent wash
        tmpRect.set(x, y, x + tw, y + thPx);
        fillPaint.setColor(withAlpha(ctx.effToastBg(th), 0.95f * alpha));
        c.drawRoundRect(tmpRect, rad, rad, fillPaint);
        fillPaint.setColor(withAlpha(c1, 0.14f * alpha));
        c.drawRoundRect(tmpRect, rad, rad, fillPaint);

        // Accent-tinted crisp border
        strokePaint.setShader(null);
        strokePaint.setStrokeWidth(dp(0.95f));
        strokePaint.setColor(withAlpha(c1, 0.75f * alpha));
        c.drawRoundRect(tmpRect, rad, rad, strokePaint);

        // Leading status accent indicator
        float dotCy = isVol ? (y + (thPx - dp(3f)) * 0.5f) : (y + thPx * 0.5f);
        if (th.bg == AppTheme.BgStyle.CYBER_HUD) {
            fillPaint.setColor(withAlpha(c1, 0.98f * alpha));
            c.drawRect(x + dp(6f), dotCy - dp(3.2f), x + dp(7.8f), dotCy + dp(3.2f), fillPaint);
        } else {
            fillPaint.setColor(withAlpha(c1, 0.28f * alpha));
            c.drawCircle(x + dp(7.5f), dotCy, dp(3.6f), fillPaint);
            fillPaint.setColor(withAlpha(c1, 0.98f * alpha));
            c.drawCircle(x + dp(7.5f), dotCy, dp(1.9f), fillPaint);
        }

        // Live mini volume meter bar for volume/mute toasts
        if (isVol && audioManager != null) {
            int curV = audioManager.getStreamVolume(AudioManager.STREAM_MUSIC);
            int maxV = Math.max(1, audioManager.getStreamMaxVolume(AudioManager.STREAM_MUSIC));
            float vRatio = clamp01(curV / (float) maxV);
            float barL = x + dp(7f);
            float barR = x + tw - dp(7f);
            float barT = y + thPx - dp(3.5f);
            float barH = dp(1.8f);
            tmpRect.set(barL, barT, barR, barT + barH);
            fillPaint.setColor(rgba(255, 255, 255, 0.16f * alpha));
            c.drawRoundRect(tmpRect, barH * 0.5f, barH * 0.5f, fillPaint);
            if (vRatio > 0.005f) {
                float fw = Math.max(barH, (barR - barL) * vRatio);
                tmpRect.set(barL, barT, barL + fw, barT + barH);
                fillPaint.setColor(withAlpha(c1, 0.96f * alpha));
                c.drawRoundRect(tmpRect, barH * 0.5f, barH * 0.5f, fillPaint);
            }
        }

        textPaint.setColor(rgba(255, 255, 255, 0.98f * alpha));
        textPaint.setTextAlign(Paint.Align.CENTER);
        Paint.FontMetrics fm = textPaint.getFontMetrics();
        float textLeft = x + dp(12f);
        float textRight = x + tw - dp(5f);
        float textCy = isVol ? (y + (thPx - dp(3f)) * 0.5f) : (y + thPx * 0.5f);
        c.drawText(toastText, (textLeft + textRight) * 0.5f, textCy - (fm.ascent + fm.descent) * 0.5f, textPaint);
    }
}