package com.frost343.spotifyglass.overlay;

import android.graphics.Color;
import android.graphics.LinearGradient;
import android.graphics.RadialGradient;
import android.graphics.Shader;

import com.frost343.spotifyglass.AppPrefs;
import com.frost343.spotifyglass.AppTheme;
import com.frost343.spotifyglass.LiquidGlassOverlayView.Mode;

import static com.frost343.spotifyglass.overlay.OverlayDrawUtils.*;

/**
 * Caches background, aurora, and rim gradients for all 26 themes.
 * Rebuilt only when dimensions, mode, colors, opacity, tint level, or theme change.
 */
public final class OverlayShaderCache {
    public Shader cachedBgTint;
    public Shader cachedAurora1;
    public Shader cachedAurora2;
    public Shader cachedRim;

    private int shaderW = -1;
    private int shaderH = -1;
    private Mode shaderMode = null;
    private int shaderC1 = 0;
    private int shaderC2 = 0;
    private int shaderAmb = 0;
    private float shaderOp = -1f;
    private boolean shaderLight = false;
    private int shaderTintLevel = -1;
    private int shaderThemeId = -1;

    public void invalidate() {
        shaderThemeId = -1;
    }

    public void ensureShaders(OverlayRenderContext ctx, float w, float h, float op, AppTheme th) {
        int iw = Math.round(w);
        int ih = Math.round(h);
        int c1 = ctx.effAccent1(th);
        int c2 = ctx.effAccent2(th);
        int amb = ctx.curAmbient;
        int tintLevel = (ctx.tintFactor() > 0.001f) ? ctx.prefs.tintLevel : AppPrefs.TINT_OFF;
        Mode mode = ctx.mode;
        if (iw == shaderW && ih == shaderH && mode == shaderMode
                && c1 == shaderC1 && c2 == shaderC2 && amb == shaderAmb
                && Math.abs(op - shaderOp) < 0.005f
                && th.isLight == shaderLight && tintLevel == shaderTintLevel
                && th.id == shaderThemeId) {
            return;
        }
        shaderW = iw;
        shaderH = ih;
        shaderMode = mode;
        shaderC1 = c1;
        shaderC2 = c2;
        shaderAmb = amb;
        shaderOp = op;
        shaderLight = th.isLight;
        shaderTintLevel = tintLevel;
        shaderThemeId = th.id;

        boolean tint = (tintLevel != AppPrefs.TINT_OFF);
        float ts = ctx.effTintScale(th);
        float opNorm = clamp01((op - 0.10f) / 0.85f);
        float washOp = lerp(0.24f, 1.10f, opNorm);
        float glowOp = lerp(0.42f, 1.08f, opNorm);
        cachedBgTint = null;
        cachedAurora1 = null;
        cachedAurora2 = null;

        if (th.bg == AppTheme.BgStyle.STEALTH) {
            if (tint && mode != Mode.EDGE_TAB) {
                cachedBgTint = new LinearGradient(
                        0f, 0f, w, h,
                        new int[]{withAlpha(c1, Math.min(0.48f, 0.20f * washOp * ts)), withAlpha(c2, Math.min(0.38f, 0.12f * washOp * ts))},
                        null, Shader.TileMode.CLAMP
                );
                cachedAurora1 = new RadialGradient(
                        ctx.dp(28f), ctx.dp(24f), Math.max(w * 0.42f, 10f),
                        new int[]{withAlpha(c1, 0.18f * glowOp), Color.TRANSPARENT},
                        null, Shader.TileMode.CLAMP
                );
            }
        } else if (th.bg == AppTheme.BgStyle.HORIZON) {
            cachedBgTint = new LinearGradient(
                    0f, 0f, 0f, h,
                    new int[]{
                            withAlpha(c1, Math.min(0.96f, 0.34f * washOp * ts)),
                            withAlpha(lerpColor(c1, c2, 0.5f), Math.min(0.96f, 0.14f * washOp * ts)),
                            withAlpha(c2, Math.min(0.96f, 0.26f * washOp * ts))
                    },
                    new float[]{0f, 0.55f, 1f},
                    Shader.TileMode.CLAMP
            );
            if (mode != Mode.EDGE_TAB) {
                cachedAurora1 = new RadialGradient(
                        w * 0.5f, 0f, Math.max(w * 0.58f, 10f),
                        new int[]{withAlpha(c2, Math.min(0.92f, 0.40f * glowOp * ts)), withAlpha(c1, Math.min(0.85f, 0.16f * glowOp * ts)), Color.TRANSPARENT},
                        new float[]{0f, 0.55f, 1f},
                        Shader.TileMode.CLAMP
                );
            }
        } else if (th.bg == AppTheme.BgStyle.VINYL_DECK) {
            int bot = ctx.retintColor(rgba(6, 12, 8, Math.min(0.94f, 0.36f * washOp)), lerpColor(Color.rgb(8, 10, 14), c2, 0.24f), 0.9f);
            cachedBgTint = new LinearGradient(
                    0f, 0f, 0f, h,
                    new int[]{
                            withAlpha(c1, Math.min(0.95f, 0.22f * washOp * ts)),
                            withAlpha(c2, Math.min(0.92f, 0.09f * washOp * ts)),
                            bot
                    },
                    new float[]{0f, 0.45f, 1f},
                    Shader.TileMode.CLAMP
            );
            if (mode != Mode.EDGE_TAB) {
                cachedAurora1 = new RadialGradient(
                        ctx.dp(30f), ctx.dp(26f), Math.max(w * 0.44f, 10f),
                        new int[]{withAlpha(c1, Math.min(0.90f, 0.30f * glowOp * ts)), Color.TRANSPARENT},
                        null, Shader.TileMode.CLAMP
                );
            }
        } else if (th.bg == AppTheme.BgStyle.FROST_SLAB) {
            int bot = ctx.retintColor(rgba(26, 33, 46, Math.min(0.92f, 0.32f * washOp)), lerpColor(Color.rgb(20, 24, 34), c2, 0.24f), 0.85f);
            cachedBgTint = new LinearGradient(
                    0f, 0f, 0f, h,
                    new int[]{
                            withAlpha(c1, Math.min(0.92f, 0.22f * washOp * ts)),
                            withAlpha(c2, Math.min(0.92f, 0.14f * washOp * ts)),
                            bot
                    },
                    new float[]{0f, 0.48f, 1f},
                    Shader.TileMode.CLAMP
            );
            if (mode != Mode.EDGE_TAB) {
                int frostGlow = ctx.retintColor(rgba(143, 214, 198, Math.min(0.85f, 0.22f * glowOp * ts)), c2, 0.90f);
                cachedAurora1 = new RadialGradient(
                        w * 0.78f, ctx.dp(6f), Math.max(w * 0.50f, 10f),
                        new int[]{frostGlow, withAlpha(c1, Math.min(0.80f, 0.10f * glowOp * ts)), Color.TRANSPARENT},
                        new float[]{0f, 0.52f, 1f},
                        Shader.TileMode.CLAMP
                );
            }
        } else if (th.bg == AppTheme.BgStyle.BENTO) {
            cachedBgTint = new LinearGradient(
                    0f, 0f, w, h,
                    new int[]{
                            withAlpha(c1, Math.min(0.96f, 0.28f * washOp * ts)),
                            withAlpha(lerpColor(c1, c2, 0.5f), Math.min(0.92f, 0.12f * washOp * ts)),
                            withAlpha(c2, Math.min(0.96f, 0.24f * washOp * ts))
                    },
                    new float[]{0f, 0.5f, 1f},
                    Shader.TileMode.CLAMP
            );
            if (mode != Mode.EDGE_TAB) {
                cachedAurora1 = new RadialGradient(
                        w * 0.18f, h * 0.28f, Math.max(w * 0.52f, 10f),
                        new int[]{withAlpha(c1, Math.min(0.88f, 0.28f * glowOp * ts)), Color.TRANSPARENT},
                        null, Shader.TileMode.CLAMP
                );
                int bento2 = ctx.retintColor(rgba(245, 194, 231, Math.min(0.85f, 0.22f * glowOp * ts)), c2, 0.92f);
                cachedAurora2 = new RadialGradient(
                        w * 0.84f, h * 0.78f, Math.max(w * 0.50f, 10f),
                        new int[]{bento2, Color.TRANSPARENT},
                        null, Shader.TileMode.CLAMP
                );
            }
        } else if (th.bg == AppTheme.BgStyle.CYBER_HUD) {
            int mid = ctx.retintColor(rgba(16, 18, 32, Math.min(0.92f, 0.28f * washOp)), lerpColor(Color.rgb(14, 16, 24), c1, 0.20f), 0.85f);
            cachedBgTint = new LinearGradient(
                    0f, 0f, 0f, h,
                    new int[]{
                            withAlpha(c1, Math.min(0.92f, 0.22f * washOp * ts)),
                            mid,
                            withAlpha(c2, Math.min(0.92f, 0.20f * washOp * ts))
                    },
                    new float[]{0f, 0.48f, 1f},
                    Shader.TileMode.CLAMP
            );
            if (mode != Mode.EDGE_TAB) {
                cachedAurora1 = new RadialGradient(
                        ctx.dp(32f), ctx.dp(26f), Math.max(w * 0.44f, 10f),
                        new int[]{withAlpha(c1, Math.min(0.88f, 0.26f * glowOp * ts)), Color.TRANSPARENT},
                        null, Shader.TileMode.CLAMP
                );
            }
        } else if (th.bg == AppTheme.BgStyle.VINTAGE_DECK) {
            int bot = ctx.retintColor(rgba(12, 8, 5, Math.min(0.94f, 0.44f * washOp)), lerpColor(Color.rgb(10, 10, 14), c2, 0.22f), 0.85f);
            cachedBgTint = new LinearGradient(
                    0f, 0f, 0f, h,
                    new int[]{
                            withAlpha(c1, Math.min(0.92f, 0.18f * washOp * ts)),
                            withAlpha(c2, Math.min(0.90f, 0.10f * washOp * ts)),
                            bot
                    },
                    new float[]{0f, 0.5f, 1f},
                    Shader.TileMode.CLAMP
            );
            if (mode != Mode.EDGE_TAB) {
                cachedAurora1 = new RadialGradient(
                        ctx.dp(32f), ctx.dp(24f), Math.max(w * 0.42f, 10f),
                        new int[]{withAlpha(c1, Math.min(0.82f, 0.20f * glowOp * ts)), Color.TRANSPARENT},
                        null, Shader.TileMode.CLAMP
                );
            }
        } else if (th.bg == AppTheme.BgStyle.AERO_GLASS) {
            int bot = ctx.retintColor(rgba(12, 40, 66, Math.min(0.90f, 0.22f * washOp)), lerpColor(Color.rgb(12, 20, 32), c2, 0.35f), 0.88f);
            cachedBgTint = new LinearGradient(
                    0f, 0f, 0f, h,
                    new int[]{
                            withAlpha(c1, Math.min(0.92f, 0.26f * washOp * ts)),
                            withAlpha(c2, Math.min(0.90f, 0.18f * washOp * ts)),
                            bot
                    },
                    new float[]{0f, 0.48f, 1f},
                    Shader.TileMode.CLAMP
            );
            if (mode != Mode.EDGE_TAB) {
                cachedAurora1 = new RadialGradient(
                        w * 0.84f, h * 0.82f, Math.max(w * 0.48f, 10f),
                        new int[]{withAlpha(c1, Math.min(0.86f, 0.26f * glowOp * ts)), Color.TRANSPARENT},
                        null, Shader.TileMode.CLAMP
                );
            }
        } else if (th.bg == AppTheme.BgStyle.WHATSAPP) {
            int top = ctx.retintColor(rgba(0, 92, 75, Math.min(0.92f, 0.28f * washOp * ts)), c1, 0.88f);
            int bot = ctx.retintColor(rgba(10, 20, 26, Math.min(0.94f, 0.35f * washOp)), lerpColor(Color.rgb(10, 14, 18), c2, 0.24f), 0.85f);
            cachedBgTint = new LinearGradient(0f, 0f, 0f, h, new int[]{top, bot}, null, Shader.TileMode.CLAMP);
        } else if (th.bg == AppTheme.BgStyle.YT_MUSIC) {
            int top = ctx.retintColor(rgba(36, 8, 15, Math.min(0.94f, 0.34f * washOp * ts)), lerpColor(Color.rgb(16, 12, 18), c1, 0.38f), 0.90f);
            int bot = ctx.retintColor(rgba(8, 8, 10, Math.min(0.96f, 0.48f * washOp)), lerpColor(Color.rgb(8, 10, 14), c2, 0.16f), 0.85f);
            cachedBgTint = new LinearGradient(0f, 0f, 0f, h, new int[]{top, bot}, null, Shader.TileMode.CLAMP);
            if (mode != Mode.EDGE_TAB) {
                cachedAurora1 = new RadialGradient(
                        ctx.dp(30f), ctx.dp(26f), Math.max(w * 0.45f, 10f),
                        new int[]{withAlpha(c1, Math.min(0.88f, 0.26f * glowOp * ts)), Color.TRANSPARENT},
                        null, Shader.TileMode.CLAMP
                );
            }
        } else if (th.bg == AppTheme.BgStyle.SILVER_FILIGREE) {
            int top = ctx.retintColor(rgba(46, 56, 77, Math.min(0.94f, 0.36f * washOp * ts)), lerpColor(Color.rgb(20, 24, 34), c1, 0.35f), 0.90f);
            int bot = ctx.retintColor(rgba(13, 15, 26, Math.min(0.96f, 0.46f * washOp)), lerpColor(Color.rgb(10, 12, 18), c2, 0.22f), 0.85f);
            cachedBgTint = new LinearGradient(0f, 0f, 0f, h, new int[]{top, bot}, null, Shader.TileMode.CLAMP);
            if (mode != Mode.EDGE_TAB) {
                cachedAurora1 = new RadialGradient(
                        ctx.dp(30f), ctx.dp(26f), Math.max(w * 0.44f, 10f),
                        new int[]{withAlpha(c2, Math.min(0.86f, 0.24f * glowOp * ts)), Color.TRANSPARENT},
                        null, Shader.TileMode.CLAMP
                );
            }
        } else if (th.bg == AppTheme.BgStyle.ZZZ_STREET) {
            int top = ctx.retintColor(rgba(36, 36, 38, Math.min(0.94f, 0.34f * washOp)), lerpColor(Color.rgb(24, 24, 28), c1, 0.30f), 0.90f);
            int bot = ctx.retintColor(rgba(13, 13, 15, Math.min(0.96f, 0.48f * washOp)), lerpColor(Color.rgb(12, 12, 16), c2, 0.20f), 0.85f);
            cachedBgTint = new LinearGradient(0f, 0f, 0f, h, new int[]{top, bot}, null, Shader.TileMode.CLAMP);
            if (tint && mode != Mode.EDGE_TAB) {
                cachedAurora1 = new RadialGradient(
                        ctx.dp(32f), ctx.dp(26f), Math.max(w * 0.46f, 10f),
                        new int[]{withAlpha(c1, Math.min(0.55f, 0.22f * glowOp * ts)), Color.TRANSPARENT},
                        null, Shader.TileMode.CLAMP
                );
            }
        } else if (th.bg == AppTheme.BgStyle.ASTRAL_EXPRESS) {
            int top = ctx.retintColor(rgba(20, 36, 71, Math.min(0.94f, 0.42f * washOp * ts)), lerpColor(Color.rgb(16, 20, 36), c1, 0.36f), 0.90f);
            int bot = ctx.retintColor(rgba(8, 13, 31, Math.min(0.96f, 0.50f * washOp)), lerpColor(Color.rgb(8, 10, 20), c2, 0.24f), 0.85f);
            cachedBgTint = new LinearGradient(0f, 0f, 0f, h, new int[]{top, bot}, null, Shader.TileMode.CLAMP);
            if (mode != Mode.EDGE_TAB) {
                cachedAurora1 = new RadialGradient(
                        ctx.dp(34f), ctx.dp(24f), Math.max(w * 0.48f, 10f),
                        new int[]{withAlpha(c2, Math.min(0.88f, 0.24f * glowOp * ts)), withAlpha(c1, Math.min(0.82f, 0.12f * glowOp * ts)), Color.TRANSPARENT},
                        new float[]{0f, 0.55f, 1f}, Shader.TileMode.CLAMP
                );
            }
        } else if (th.bg == AppTheme.BgStyle.DISCORD_CLIENT) {
            int top = ctx.retintColor(rgba(51, 54, 59, Math.min(0.92f, 0.22f * washOp)), lerpColor(Color.rgb(34, 36, 44), c1, 0.30f), 0.90f);
            int bot = ctx.retintColor(rgba(31, 31, 33, Math.min(0.94f, 0.34f * washOp)), lerpColor(Color.rgb(22, 24, 30), c2, 0.22f), 0.85f);
            cachedBgTint = new LinearGradient(0f, 0f, 0f, h, new int[]{top, bot}, null, Shader.TileMode.CLAMP);
        } else if (th.bg == AppTheme.BgStyle.MINECRAFT_GUI) {
            int top = ctx.retintColor(rgba(34, 38, 43, Math.min(0.92f, 0.34f * washOp)), lerpColor(Color.rgb(24, 28, 34), c1, 0.28f), 0.90f);
            int bot = ctx.retintColor(rgba(18, 21, 26, Math.min(0.94f, 0.48f * washOp)), lerpColor(Color.rgb(14, 16, 22), c2, 0.20f), 0.85f);
            cachedBgTint = new LinearGradient(0f, 0f, 0f, h, new int[]{top, bot}, null, Shader.TileMode.CLAMP);
        } else if (th.bg == AppTheme.BgStyle.TACTICAL_HUD) {
            int top = ctx.retintColor(rgba(28, 36, 31, Math.min(0.94f, 0.36f * washOp)), lerpColor(Color.rgb(20, 24, 26), c1, 0.30f), 0.90f);
            int bot = ctx.retintColor(rgba(13, 15, 13, Math.min(0.96f, 0.50f * washOp)), lerpColor(Color.rgb(12, 14, 16), c2, 0.20f), 0.85f);
            cachedBgTint = new LinearGradient(0f, 0f, 0f, h, new int[]{top, bot}, null, Shader.TileMode.CLAMP);
        } else if (th.bg == AppTheme.BgStyle.LIFE_HUD) {
            int top = ctx.retintColor(rgba(245, 251, 255, Math.min(0.92f, 0.56f * washOp)), lerpColor(Color.WHITE, c1, 0.14f), 0.85f);
            int bot = ctx.retintColor(rgba(224, 240, 252, Math.min(0.94f, 0.66f * washOp)), lerpColor(Color.rgb(235, 244, 252), c2, 0.18f), 0.85f);
            cachedBgTint = new LinearGradient(0f, 0f, 0f, h, new int[]{top, bot}, null, Shader.TileMode.CLAMP);
            if (mode != Mode.EDGE_TAB) {
                cachedAurora1 = new RadialGradient(
                        w * 0.80f, h * 0.28f, Math.max(w * 0.42f, 10f),
                        new int[]{withAlpha(c1, Math.min(0.84f, 0.22f * glowOp * ts)), Color.TRANSPARENT},
                        new float[]{0f, 1f}, Shader.TileMode.CLAMP
                );
            }
        } else if (th.bg == AppTheme.BgStyle.MYTHIC_CREST) {
            int top = ctx.retintColor(rgba(28, 20, 51, Math.min(0.94f, 0.62f * washOp)), lerpColor(Color.rgb(18, 16, 30), c1, 0.34f), 0.90f);
            int bot = ctx.retintColor(rgba(13, 10, 26, Math.min(0.96f, 0.76f * washOp)), lerpColor(Color.rgb(10, 10, 18), c2, 0.22f), 0.85f);
            cachedBgTint = new LinearGradient(0f, 0f, 0f, h, new int[]{top, bot}, null, Shader.TileMode.CLAMP);
            if (mode != Mode.EDGE_TAB) {
                cachedAurora1 = new RadialGradient(
                        w * 0.84f, h * 0.22f, Math.max(w * 0.44f, 10f),
                        new int[]{withAlpha(c2, Math.min(0.88f, 0.24f * glowOp * ts)), Color.TRANSPARENT},
                        new float[]{0f, 1f}, Shader.TileMode.CLAMP
                );
                cachedAurora2 = new RadialGradient(
                        w * 0.18f, h * 0.82f, Math.max(w * 0.44f, 10f),
                        new int[]{withAlpha(c1, Math.min(0.86f, 0.18f * glowOp * ts)), Color.TRANSPARENT},
                        new float[]{0f, 1f}, Shader.TileMode.CLAMP
                );
            }
        } else if (th.bg == AppTheme.BgStyle.VOCALOID_STAGE) {
            // Hatsune Miku Vocaloid Concert Stage: dual teal/magenta spotlights on deep stage indigo
            cachedBgTint = new LinearGradient(
                    0f, 0f, w, h,
                    new int[]{
                            withAlpha(c1, Math.min(0.90f, 0.26f * washOp * ts)),
                            ctx.retintColor(rgba(12, 18, 30, Math.min(0.92f, 0.34f * washOp)), lerpColor(Color.rgb(12, 16, 26), c1, 0.22f), 0.85f),
                            withAlpha(c2, Math.min(0.90f, 0.24f * washOp * ts))
                    },
                    new float[]{0f, 0.50f, 1f},
                    Shader.TileMode.CLAMP
            );
            if (mode != Mode.EDGE_TAB) {
                cachedAurora1 = new RadialGradient(
                        w * 0.20f, ctx.dp(12f), Math.max(w * 0.54f, 10f),
                        new int[]{withAlpha(c1, Math.min(0.88f, 0.32f * glowOp * ts)), Color.TRANSPARENT},
                        null, Shader.TileMode.CLAMP
                );
                cachedAurora2 = new RadialGradient(
                        w * 0.86f, h * 0.72f, Math.max(w * 0.50f, 10f),
                        new int[]{withAlpha(c2, Math.min(0.86f, 0.26f * glowOp * ts)), Color.TRANSPARENT},
                        null, Shader.TileMode.CLAMP
                );
            }
        } else if (th.bg == AppTheme.BgStyle.CHIMERA_STAGE) {
            // Kasane Teto: Parisian burgundy velvet & warm brass coat crown glow
            int top = ctx.retintColor(rgba(51, 15, 25, Math.min(0.95f, 0.56f * washOp)), lerpColor(Color.rgb(28, 12, 16), c1, 0.32f), 0.90f);
            int bot = ctx.retintColor(rgba(28, 10, 15, Math.min(0.96f, 0.62f * washOp)), lerpColor(Color.rgb(20, 10, 14), c2, 0.20f), 0.85f);
            cachedBgTint = new LinearGradient(0f, 0f, w * 0.3f, h, new int[]{top, bot}, null, Shader.TileMode.CLAMP);
            if (mode != Mode.EDGE_TAB) {
                cachedAurora1 = new RadialGradient(
                        w * 0.50f, 0f, Math.max(w * 0.58f, 10f),
                        new int[]{withAlpha(c1, Math.min(0.84f, 0.28f * glowOp * ts)), Color.TRANSPARENT},
                        null, Shader.TileMode.CLAMP
                );
                cachedAurora2 = new RadialGradient(
                        w * 0.86f, h * 0.24f, Math.max(w * 0.44f, 10f),
                        new int[]{withAlpha(c2, Math.min(0.76f, 0.20f * glowOp * ts)), Color.TRANSPARENT},
                        null, Shader.TileMode.CLAMP
                );
            }
        } else if (th.bg == AppTheme.BgStyle.NERU_PHONE) {
            // Akita Neru: Matte graphite 2007 Keitai chassis with crisp yellow-amber corner glow
            int top = ctx.retintColor(rgba(22, 24, 28, Math.min(0.96f, 0.68f * washOp)), lerpColor(Color.rgb(16, 17, 20), c1, 0.16f), 0.85f);
            int bot = ctx.retintColor(rgba(12, 13, 16, Math.min(0.97f, 0.78f * washOp)), lerpColor(Color.rgb(12, 13, 16), c2, 0.18f), 0.85f);
            cachedBgTint = new LinearGradient(0f, 0f, 0f, h, new int[]{top, bot}, null, Shader.TileMode.CLAMP);
            if (mode != Mode.EDGE_TAB) {
                cachedAurora1 = new RadialGradient(
                        w * 0.18f, h * 0.22f, Math.max(w * 0.46f, 10f),
                        new int[]{withAlpha(c1, Math.min(0.72f, 0.18f * glowOp * ts)), Color.TRANSPARENT},
                        null, Shader.TileMode.CLAMP
                );
            }
        } else if (th.bg == AppTheme.BgStyle.YAMATO_RIFT) {
            // DMC 5 Vergil: Obsidian midnight coat + spectral ice-blue & SDT royal violet pools
            int top = ctx.retintColor(rgba(6, 14, 32, Math.min(0.96f, 0.72f * washOp)), lerpColor(Color.rgb(8, 12, 22), c1, 0.26f), 0.90f);
            int bot = ctx.retintColor(rgba(14, 10, 32, Math.min(0.97f, 0.78f * washOp)), lerpColor(Color.rgb(10, 10, 24), c2, 0.24f), 0.88f);
            cachedBgTint = new LinearGradient(0f, 0f, w * 0.45f, h, new int[]{top, bot}, null, Shader.TileMode.CLAMP);
            if (mode != Mode.EDGE_TAB) {
                cachedAurora1 = new RadialGradient(
                        w * 0.14f, h * 0.22f, Math.max(w * 0.54f, 10f),
                        new int[]{withAlpha(c1, Math.min(0.82f, 0.28f * glowOp * ts)), Color.TRANSPARENT},
                        null, Shader.TileMode.CLAMP
                );
                cachedAurora2 = new RadialGradient(
                        w * 0.88f, h * 0.82f, Math.max(w * 0.48f, 10f),
                        new int[]{withAlpha(c2, Math.min(0.78f, 0.25f * glowOp * ts)), Color.TRANSPARENT},
                        null, Shader.TileMode.CLAMP
                );
            }
        } else if (th.bg == AppTheme.BgStyle.REBELLION_HELL) {
            // DMC 5 Dante: Charred burgundy leather + Devil Trigger crimson & molten DSD gold glow
            int top = ctx.retintColor(rgba(36, 10, 14, Math.min(0.96f, 0.76f * washOp)), lerpColor(Color.rgb(20, 8, 11), c1, 0.28f), 0.90f);
            int bot = ctx.retintColor(rgba(12, 5, 7, Math.min(0.97f, 0.84f * washOp)), lerpColor(Color.rgb(12, 6, 8), c2, 0.20f), 0.88f);
            cachedBgTint = new LinearGradient(0f, 0f, 0f, h, new int[]{top, bot}, null, Shader.TileMode.CLAMP);
            if (mode != Mode.EDGE_TAB) {
                cachedAurora1 = new RadialGradient(
                        w * 0.16f, h * 0.24f, Math.max(w * 0.50f, 10f),
                        new int[]{withAlpha(c1, Math.min(0.80f, 0.28f * glowOp * ts)), Color.TRANSPARENT},
                        null, Shader.TileMode.CLAMP
                );
                cachedAurora2 = new RadialGradient(
                        w * 0.86f, h * 0.84f, Math.max(w * 0.46f, 10f),
                        new int[]{withAlpha(c2, Math.min(0.72f, 0.22f * glowOp * ts)), Color.TRANSPARENT},
                        null, Shader.TileMode.CLAMP
                );
            }
        } else if (th.bg == AppTheme.BgStyle.HYPER_OS) {
            int bot = ctx.retintColor(rgba(14, 15, 20, Math.min(0.92f, 0.28f * washOp)), lerpColor(Color.rgb(12, 14, 20), c2, 0.20f), 0.85f);
            cachedBgTint = new LinearGradient(
                    0f, 0f, w, h,
                    new int[]{
                            withAlpha(c1, Math.min(0.92f, 0.24f * washOp * ts)),
                            withAlpha(c2, Math.min(0.88f, 0.08f * washOp * ts)),
                            bot
                    },
                    new float[]{0f, 0.45f, 1f},
                    Shader.TileMode.CLAMP
            );
            if (mode != Mode.EDGE_TAB) {
                cachedAurora1 = new RadialGradient(
                        ctx.dp(32f), ctx.dp(24f), Math.max(w * 0.46f, 10f),
                        new int[]{withAlpha(c1, Math.min(0.90f, 0.30f * glowOp * ts)), Color.TRANSPARENT},
                        null, Shader.TileMode.CLAMP
                );
            }
        } else {
            // AURORA (Oscuro & Claro)
            float a1 = Math.min(0.98f, (th.isLight ? 0.26f : 0.34f) * washOp * ts);
            float aMid = Math.min(0.98f, (th.isLight ? 0.09f : 0.14f) * washOp * ts);
            float a2 = Math.min(0.98f, (th.isLight ? 0.22f : 0.28f) * washOp * ts);
            cachedBgTint = new LinearGradient(
                    0f, 0f, w, h,
                    new int[]{withAlpha(c1, a1), withAlpha(lerpColor(c1, c2, 0.5f), aMid), withAlpha(c2, a2)},
                    new float[]{0f, 0.5f, 1f},
                    Shader.TileMode.CLAMP
            );
            if (mode != Mode.EDGE_TAB) {
                cachedAurora1 = new RadialGradient(
                        w * 0.18f, h * 0.30f, Math.max(w * 0.55f, 10f),
                        new int[]{withAlpha(c1, Math.min(0.90f, (th.isLight ? 0.26f : 0.32f) * glowOp * ts)), Color.TRANSPARENT},
                        null, Shader.TileMode.CLAMP
                );
                cachedAurora2 = new RadialGradient(
                        w * 0.85f, h * 0.78f, Math.max(w * 0.52f, 10f),
                        new int[]{withAlpha(c2, Math.min(0.88f, (th.isLight ? 0.22f : 0.26f) * glowOp * ts)), Color.TRANSPARENT},
                        null, Shader.TileMode.CLAMP
                );
            }
        }

        int[] rimColors = (tint || ts > 0.5f)
                ? new int[]{rgba(255, 255, 255, 0.94f), withAlpha(c1, 0.74f), rgba(255, 255, 255, 0.10f), withAlpha(c2, 0.58f), rgba(255, 255, 255, 0.84f)}
                : new int[]{rgba(255, 255, 255, 0.92f), ctx.effRimMidHi(th), rgba(255, 255, 255, 0.08f), ctx.effRimMidLo(th), rgba(255, 255, 255, 0.82f)};
        cachedRim = new LinearGradient(
                0f, 0f, w, h, rimColors,
                new float[]{0f, 0.18f, 0.44f, 0.74f, 1f},
                Shader.TileMode.CLAMP
        );
    }
}
