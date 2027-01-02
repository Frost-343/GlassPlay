package com.frost343.spotifyglass;

import android.graphics.Color;

/**
 * 26 curated themes with distinct visual designs (geometry, artwork frame,
 * buttons, progress bar, equalizer, and background architecture) matching
 * the Windows desktop edition of GlassPlay.
 */
public final class AppTheme {
    public static final int LIQUID_DARK = 0;
    public static final int LIQUID_LIGHT = 1;
    public static final int SPOTIFY = 2;
    public static final int NORD = 3;
    public static final int MOCHA = 4;
    public static final int TOKYO = 5;
    public static final int SUNSET = 6;
    public static final int OLED = 7;
    public static final int PULSE = 8;
    public static final int VINTAGE = 9;
    public static final int AERO = 10;
    public static final int WHATSAPP = 11;
    public static final int YT_MUSIC = 12;
    public static final int SILVER_PALACE = 13;
    public static final int ZENLESS = 14;
    public static final int STAR_RAIL = 15;
    public static final int DISCORD = 16;
    public static final int MINECRAFT = 17;
    public static final int WARZONE = 18;
    public static final int PRISM = 19;
    public static final int MYTHIC = 20;
    public static final int MIKU = 21;
    public static final int TETO = 22;
    public static final int NERU = 23;
    public static final int VERGIL = 24;
    public static final int DANTE = 25;
    public static final int COUNT = 26;

    public enum BgStyle {
        AURORA,
        VINYL_DECK,
        FROST_SLAB,
        BENTO,
        CYBER_HUD,
        HORIZON,
        STEALTH,
        HYPER_OS,
        VINTAGE_DECK,
        AERO_GLASS,
        WHATSAPP,
        YT_MUSIC,
        SILVER_FILIGREE,
        ZZZ_STREET,
        ASTRAL_EXPRESS,
        DISCORD_CLIENT,
        MINECRAFT_GUI,
        TACTICAL_HUD,
        LIFE_HUD,
        MYTHIC_CREST,
        VOCALOID_STAGE,
        CHIMERA_STAGE,
        NERU_PHONE,
        YAMATO_RIFT,
        REBELLION_HELL
    }

    public enum ArtStyle {
        SQUIRCLE,
        CIRCLE,
        VINYL,
        FRAMED,
        NEON_FRAME,
        HYPER_SQUIRCLE,
        CASSETTE_REEL,
        AERO_JEWEL,
        WA_AVATAR,
        YT_DISC,
        POCKET_WATCH,
        ZZZ_TAPE,
        STELLAR_ORB,
        DISCORD_AVATAR,
        ITEM_SLOT,
        TAC_RETICLE,
        CRYSTAL_PORTRAIT,
        HERO_FRAME,
        TWIN_RIBBON,
        TWIN_DRILLS,
        SIDE_PONYTAIL,
        YAMATO_SLASH,
        DEVIL_CREST
    }

    public enum ButtonStyle {
        GLASS_CIRCLE,
        SPOTIFY_SOLID,
        ROUNDED_SQUARE,
        SOFT_PILL,
        CYBER_SQUARE,
        MINIMAL_GHOST,
        HYPER_PILL,
        TACTILE_KEY,
        AERO_ORB,
        WA_CIRCLE,
        YT_PLAYER,
        FILIGREE_MEDALLION,
        ZZZ_CHUNKY,
        ASTRAL_GOLD,
        DISCORD_FLAT,
        STONE_BLOCK,
        TAC_SWITCH,
        LIFE_BUBBLE,
        SKILL_HEX,
        MIKU_SYNTH,
        TETO_DRILL,
        NERU_KEY,
        YAMATO_HILT,
        DEVIL_TRIGGER
    }

    public enum ProgressStyle {
        SMOOTH_GRADIENT,
        SOLID_SPOTIFY,
        TICKED,
        THICK_PILL,
        LED_SEGMENTS,
        HAIRLINE_TICK,
        HYPER_WAVE,
        ANALOG_SCALE,
        AERO_GLOSS,
        WA_VOICE_WAVE,
        YT_RED_BAR,
        ORNATE_RAIL,
        ZZZ_HAZARD,
        WARP_TRAIL,
        DISCORD_BAR,
        XP_BAR,
        ARMOR_PLATES,
        MOOD_BAR,
        MANA_BAR,
        VOCALOID_PITCH,
        UTAU_WAVE,
        NERU_BEEP,
        JUDGMENT_CUT,
        STYLE_GAUGE
    }

    public enum EqStyle {
        BARS_3,
        BARS_5,
        BARS_4_FLAT,
        DOTS_3,
        THIN_LINES,
        HYPER_CAPSULES,
        VU_METER,
        AERO_BARS,
        WA_WAVE,
        YT_BARS,
        SILVER_CHIMES,
        ZZZ_BLOCKS,
        STARLIGHT_SPIKES,
        DISCORD_VOICE,
        PIXEL_BARS,
        RADAR_PING,
        MOOD_BARS,
        MYTHIC_BLADES,
        MIKU_BARS,
        TETO_DRILLS,
        NERU_SIGNAL,
        MIRAGE_BLADES,
        HELLFIRE_BARS
    }

    public final int id;
    public final String label;
    public final boolean isLight;
    public final int baseRgb;
    public final float baseAlphaScale;
    public final float baseAlphaBias;
    public final float baseAlphaMin;
    public final float baseAlphaMax;
    public final int accent1;
    public final int accent2;
    public final int textMain;
    public final int textSub;
    public final int textMuted;
    public final int divider;
    public final int surfaceBg;
    public final int surfaceBd;
    public final int railBg;
    public final int railFg;
    public final int thumb;
    public final int rimBevel;
    public final int rimMidHi;
    public final int rimMidLo;
    public final int wmCol;
    public final int toastBg;
    public final float tintScale;

    // Design geometry & traits
    public final float pillRadiusDp;
    public final float cardRadiusDp;
    public final float chipRadiusDp;
    public final float capsuleRadiusDp;
    public final BgStyle bg;
    public final ArtStyle art;
    public final ButtonStyle button;
    public final ProgressStyle progress;
    public final EqStyle eq;

    private AppTheme(
            int id, String label, boolean isLight,
            int baseRgb, float baseAlphaScale, float baseAlphaBias, float baseAlphaMin, float baseAlphaMax,
            int accent1, int accent2,
            int textMain, int textSub, int textMuted, int divider,
            int surfaceBg, int surfaceBd, int railBg, int railFg, int thumb,
            int rimBevel, int rimMidHi, int rimMidLo, int wmCol, int toastBg,
            float tintScale,
            float pillRadiusDp, float cardRadiusDp, float chipRadiusDp, float capsuleRadiusDp,
            BgStyle bg, ArtStyle art, ButtonStyle button, ProgressStyle progress, EqStyle eq) {
        this.id = id;
        this.label = label;
        this.isLight = isLight;
        this.baseRgb = baseRgb;
        this.baseAlphaScale = baseAlphaScale;
        this.baseAlphaBias = baseAlphaBias;
        this.baseAlphaMin = baseAlphaMin;
        this.baseAlphaMax = baseAlphaMax;
        this.accent1 = accent1;
        this.accent2 = accent2;
        this.textMain = textMain;
        this.textSub = textSub;
        this.textMuted = textMuted;
        this.divider = divider;
        this.surfaceBg = surfaceBg;
        this.surfaceBd = surfaceBd;
        this.railBg = railBg;
        this.railFg = railFg;
        this.thumb = thumb;
        this.rimBevel = rimBevel;
        this.rimMidHi = rimMidHi;
        this.rimMidLo = rimMidLo;
        this.wmCol = wmCol;
        this.toastBg = toastBg;
        this.tintScale = tintScale;
        this.pillRadiusDp = pillRadiusDp;
        this.cardRadiusDp = cardRadiusDp;
        this.chipRadiusDp = chipRadiusDp;
        this.capsuleRadiusDp = capsuleRadiusDp;
        this.bg = bg;
        this.art = art;
        this.button = button;
        this.progress = progress;
        this.eq = eq;
    }

    private static int argb(float a, int r, int g, int b) {
        return Color.argb(Math.max(0, Math.min(255, Math.round(a * 255f))), r, g, b);
    }

    public static final AppTheme[] ALL = new AppTheme[]{
            // 0: Oscuro (Liquid Glass)
            new AppTheme(
                    LIQUID_DARK, "Oscuro", false,
                    Color.rgb(13, 14, 19), 0.62f, 0.04f, 0.08f, 0.72f,
                    Color.rgb(30, 215, 96), Color.rgb(64, 165, 255),
                    argb(0.97f, 255, 255, 255), argb(0.74f, 255, 255, 255), argb(0.56f, 255, 255, 255),
                    argb(0.18f, 255, 255, 255),
                    argb(0.11f, 255, 255, 255), argb(0.26f, 255, 255, 255),
                    argb(0.20f, 255, 255, 255), argb(0.92f, 255, 255, 255), Color.WHITE,
                    argb(0.16f, 255, 255, 255), argb(0.34f, 255, 255, 255), argb(0.28f, 255, 255, 255),
                    argb(0.40f, 255, 255, 255), argb(0.84f, 14, 18, 26),
                    1.0f,
                    18f, 20f, 10f, 12f,
                    BgStyle.AURORA, ArtStyle.SQUIRCLE, ButtonStyle.GLASS_CIRCLE, ProgressStyle.SMOOTH_GRADIENT, EqStyle.BARS_3
            ),
            // 1: Claro (Frosted Pearl)
            new AppTheme(
                    LIQUID_LIGHT, "Claro", true,
                    Color.rgb(247, 250, 255), 0.54f, 0.08f, 0.12f, 0.74f,
                    Color.rgb(22, 163, 74), Color.rgb(59, 130, 246),
                    argb(0.95f, 16, 20, 28), argb(0.72f, 24, 30, 42), argb(0.56f, 24, 30, 42),
                    argb(0.15f, 20, 30, 48),
                    argb(0.38f, 255, 255, 255), argb(0.68f, 255, 255, 255),
                    argb(0.18f, 18, 24, 36), argb(0.78f, 18, 24, 36), Color.WHITE,
                    argb(0.42f, 255, 255, 255), argb(0.52f, 255, 255, 255), argb(0.36f, 255, 255, 255),
                    argb(0.46f, 20, 28, 42), argb(0.84f, 20, 25, 35),
                    0.92f,
                    18f, 20f, 10f, 12f,
                    BgStyle.AURORA, ArtStyle.CIRCLE, ButtonStyle.GLASS_CIRCLE, ProgressStyle.SMOOTH_GRADIENT, EqStyle.BARS_3
            ),
            // 2: Spotify (Vinyl Deck)
            new AppTheme(
                    SPOTIFY, "Vinyl", false,
                    Color.rgb(10, 20, 14), 0.68f, 0.06f, 0.12f, 0.80f,
                    Color.rgb(30, 215, 96), Color.rgb(20, 131, 59),
                    argb(0.98f, 242, 255, 245), argb(0.76f, 194, 232, 204), argb(0.60f, 163, 204, 176),
                    argb(0.22f, 89, 217, 133),
                    argb(0.11f, 30, 215, 96), argb(0.26f, 89, 230, 138),
                    argb(0.18f, 179, 242, 199), argb(0.96f, 30, 215, 96), Color.rgb(245, 255, 247),
                    argb(0.18f, 102, 242, 148), argb(0.42f, 46, 219, 107), argb(0.32f, 26, 140, 71),
                    argb(0.44f, 184, 230, 196), argb(0.88f, 12, 26, 18),
                    0.95f,
                    16f, 16f, 7.5f, 10f,
                    BgStyle.VINYL_DECK, ArtStyle.VINYL, ButtonStyle.SPOTIFY_SOLID, ProgressStyle.SOLID_SPOTIFY, EqStyle.BARS_5
            ),
            // 3: Nord (Frost Slab)
            new AppTheme(
                    NORD, "Nord", false,
                    Color.rgb(40, 48, 62), 0.68f, 0.08f, 0.14f, 0.82f,
                    Color.rgb(136, 192, 208), Color.rgb(94, 129, 172),
                    argb(0.97f, 236, 239, 244), argb(0.78f, 216, 222, 233), argb(0.62f, 189, 201, 217),
                    argb(0.24f, 136, 192, 208),
                    argb(0.12f, 136, 192, 208), argb(0.26f, 216, 222, 233),
                    argb(0.20f, 216, 222, 233), argb(0.95f, 136, 192, 208), Color.rgb(236, 239, 244),
                    argb(0.20f, 216, 222, 233), argb(0.44f, 136, 192, 208), argb(0.36f, 94, 129, 172),
                    argb(0.44f, 199, 209, 224), argb(0.88f, 46, 52, 64),
                    0.90f,
                    13f, 12f, 6.5f, 8.5f,
                    BgStyle.FROST_SLAB, ArtStyle.FRAMED, ButtonStyle.ROUNDED_SQUARE, ProgressStyle.TICKED, EqStyle.BARS_4_FLAT
            ),
            // 4: Mocha (Catppuccin Bento)
            new AppTheme(
                    MOCHA, "Mocha", false,
                    Color.rgb(30, 30, 46), 0.68f, 0.08f, 0.14f, 0.84f,
                    Color.rgb(203, 166, 247), Color.rgb(137, 180, 250),
                    argb(0.98f, 205, 214, 244), argb(0.78f, 186, 194, 222), argb(0.62f, 166, 173, 200),
                    argb(0.22f, 203, 166, 247),
                    argb(0.12f, 203, 166, 247), argb(0.24f, 205, 214, 244),
                    argb(0.18f, 205, 214, 244), argb(0.96f, 203, 166, 247), Color.rgb(235, 230, 250),
                    argb(0.18f, 203, 166, 247), argb(0.42f, 203, 166, 247), argb(0.36f, 137, 180, 250),
                    argb(0.44f, 186, 194, 222), argb(0.90f, 24, 24, 37),
                    0.92f,
                    18f, 20f, 10f, 12f,
                    BgStyle.BENTO, ArtStyle.SQUIRCLE, ButtonStyle.SOFT_PILL, ProgressStyle.THICK_PILL, EqStyle.DOTS_3
            ),
            // 5: Tokyo (Cyberpunk HUD)
            new AppTheme(
                    TOKYO, "Tokyo", false,
                    Color.rgb(20, 22, 36), 0.68f, 0.08f, 0.14f, 0.84f,
                    Color.rgb(122, 162, 247), Color.rgb(187, 154, 247),
                    argb(0.98f, 192, 202, 245), argb(0.78f, 169, 177, 214), argb(0.62f, 138, 148, 189),
                    argb(0.24f, 122, 162, 247),
                    argb(0.12f, 122, 162, 247), argb(0.28f, 187, 154, 247),
                    argb(0.18f, 192, 202, 245), argb(0.96f, 122, 162, 247), Color.rgb(227, 235, 255),
                    argb(0.20f, 122, 162, 247), argb(0.46f, 122, 162, 247), argb(0.38f, 187, 154, 247),
                    argb(0.44f, 169, 177, 214), argb(0.90f, 20, 22, 38),
                    0.96f,
                    7f, 8f, 4.5f, 6f,
                    BgStyle.CYBER_HUD, ArtStyle.NEON_FRAME, ButtonStyle.CYBER_SQUARE, ProgressStyle.LED_SEGMENTS, EqStyle.BARS_5
            ),
            // 6: Sunset (Warm Horizon)
            new AppTheme(
                    SUNSET, "Sunset", false,
                    Color.rgb(32, 19, 25), 0.68f, 0.07f, 0.13f, 0.82f,
                    Color.rgb(255, 126, 103), Color.rgb(255, 179, 71),
                    argb(0.98f, 255, 241, 230), argb(0.78f, 242, 209, 191), argb(0.62f, 217, 176, 158),
                    argb(0.24f, 255, 148, 107),
                    argb(0.12f, 255, 140, 102), argb(0.26f, 255, 179, 102),
                    argb(0.18f, 255, 224, 204), argb(0.96f, 255, 140, 102), Color.rgb(255, 245, 235),
                    argb(0.18f, 255, 179, 117), argb(0.44f, 255, 133, 102), argb(0.36f, 255, 184, 77),
                    argb(0.44f, 235, 196, 179), argb(0.90f, 40, 22, 30),
                    0.96f,
                    17f, 18f, 9.5f, 11.5f,
                    BgStyle.HORIZON, ArtStyle.SQUIRCLE, ButtonStyle.GLASS_CIRCLE, ProgressStyle.SMOOTH_GRADIENT, EqStyle.DOTS_3
            ),
            // 7: OLED (Stealth Monochrome)
            new AppTheme(
                    OLED, "OLED", false,
                    Color.rgb(0, 0, 0), 0.84f, 0.12f, 0.18f, 0.96f,
                    Color.rgb(230, 235, 245), Color.rgb(120, 130, 150),
                    argb(0.99f, 255, 255, 255), argb(0.76f, 209, 214, 224), argb(0.58f, 163, 168, 184),
                    argb(0.16f, 255, 255, 255),
                    argb(0.08f, 255, 255, 255), argb(0.22f, 255, 255, 255),
                    argb(0.18f, 255, 255, 255), argb(0.96f, 255, 255, 255), Color.WHITE,
                    argb(0.12f, 255, 255, 255), argb(0.30f, 255, 255, 255), argb(0.22f, 255, 255, 255),
                    argb(0.42f, 194, 199, 209), argb(0.92f, 8, 8, 12),
                    0.45f,
                    12f, 12f, 5.5f, 8f,
                    BgStyle.STEALTH, ArtStyle.FRAMED, ButtonStyle.MINIMAL_GHOST, ProgressStyle.HAIRLINE_TICK, EqStyle.THIN_LINES
            ),
            // 8: Pulse (HyperOS Inspired)
            new AppTheme(
                    PULSE, "Pulse", false,
                    Color.rgb(20, 21, 26), 0.68f, 0.08f, 0.14f, 0.84f,
                    Color.rgb(255, 105, 0), Color.rgb(255, 152, 56),
                    argb(0.98f, 255, 255, 255), argb(0.76f, 217, 219, 230), argb(0.60f, 173, 179, 194),
                    argb(0.22f, 255, 133, 46),
                    argb(0.10f, 255, 255, 255), argb(0.18f, 255, 255, 255),
                    argb(0.18f, 255, 255, 255), argb(0.98f, 255, 105, 0), Color.WHITE,
                    argb(0.18f, 255, 199, 153), argb(0.48f, 255, 115, 20), argb(0.34f, 255, 158, 66),
                    argb(0.42f, 209, 212, 224), argb(0.92f, 28, 30, 38),
                    0.88f,
                    18f, 21f, 10f, 12f,
                    BgStyle.HYPER_OS, ArtStyle.HYPER_SQUIRCLE, ButtonStyle.HYPER_PILL, ProgressStyle.HYPER_WAVE, EqStyle.HYPER_CAPSULES
            ),
            // 9: Vintage (Analog Hi-Fi / Cassette Deck)
            new AppTheme(
                    VINTAGE, "Vintage", false,
                    Color.rgb(28, 22, 17), 0.78f, 0.12f, 0.18f, 0.92f,
                    Color.rgb(232, 168, 72), Color.rgb(184, 115, 58),
                    argb(0.98f, 247, 236, 216), argb(0.80f, 217, 196, 166), argb(0.68f, 186, 163, 130),
                    argb(0.28f, 214, 168, 97),
                    argb(0.55f, 56, 43, 31), argb(0.42f, 217, 171, 97),
                    argb(0.72f, 36, 26, 18), argb(0.96f, 232, 168, 72), Color.rgb(235, 70, 42),
                    argb(0.28f, 235, 194, 117), argb(0.62f, 224, 171, 92), argb(0.48f, 173, 117, 61),
                    argb(0.48f, 204, 179, 138), argb(0.92f, 36, 26, 18),
                    0.55f,
                    11f, 12f, 5f, 6.5f,
                    BgStyle.VINTAGE_DECK, ArtStyle.CASSETTE_REEL, ButtonStyle.TACTILE_KEY, ProgressStyle.ANALOG_SCALE, EqStyle.VU_METER
            ),
            // 10: Aero (Windows 7 Frutiger Aero Glass)
            new AppTheme(
                    AERO, "Aero", false,
                    Color.rgb(24, 62, 92), 0.54f, 0.06f, 0.10f, 0.70f,
                    Color.rgb(94, 204, 255), Color.rgb(34, 134, 224),
                    argb(0.99f, 255, 255, 255), argb(0.84f, 219, 242, 255), argb(0.68f, 194, 227, 250),
                    argb(0.30f, 209, 242, 255),
                    argb(0.16f, 191, 235, 255), argb(0.56f, 235, 250, 255),
                    argb(0.58f, 15, 36, 56), argb(0.98f, 94, 204, 255), Color.rgb(240, 252, 255),
                    argb(0.54f, 255, 255, 255), argb(0.68f, 217, 245, 255), argb(0.52f, 94, 204, 255),
                    argb(0.52f, 214, 240, 255), argb(0.92f, 23, 51, 76),
                    0.54f,
                    14f, 14f, 6.5f, 9.5f,
                    BgStyle.AERO_GLASS, ArtStyle.AERO_JEWEL, ButtonStyle.AERO_ORB, ProgressStyle.AERO_GLOSS, EqStyle.AERO_BARS
            ),
            // 11: WhatsApp (Dark Mode + Voice Note UI)
            new AppTheme(
                    WHATSAPP, "Chat", false,
                    Color.rgb(11, 20, 26), 0.76f, 0.10f, 0.16f, 0.88f,
                    Color.rgb(37, 211, 102), Color.rgb(83, 189, 235),
                    argb(0.99f, 233, 237, 239), argb(0.90f, 134, 150, 160), argb(0.72f, 134, 150, 160),
                    argb(0.22f, 37, 211, 102),
                    argb(0.62f, 31, 44, 52), argb(0.28f, 37, 211, 102),
                    argb(0.30f, 134, 150, 160), argb(0.98f, 37, 211, 102), Color.rgb(83, 189, 235),
                    argb(0.20f, 37, 211, 102), argb(0.52f, 37, 211, 102), argb(0.44f, 83, 189, 235),
                    argb(0.50f, 134, 150, 160), argb(0.94f, 0, 71, 59),
                    0.68f,
                    18f, 18f, 9.5f, 12f,
                    BgStyle.WHATSAPP, ArtStyle.WA_AVATAR, ButtonStyle.WA_CIRCLE, ProgressStyle.WA_VOICE_WAVE, EqStyle.WA_WAVE
            ),
            // 12: YouTube Music (Dark Studio + Red Player Bar)
            new AppTheme(
                    YT_MUSIC, "Crimson", false,
                    Color.rgb(12, 12, 14), 0.78f, 0.10f, 0.16f, 0.92f,
                    Color.rgb(255, 0, 51), Color.rgb(255, 78, 69),
                    argb(0.99f, 255, 255, 255), argb(0.92f, 170, 170, 170), argb(0.72f, 153, 153, 158),
                    argb(0.14f, 255, 255, 255),
                    argb(0.08f, 255, 255, 255), argb(0.16f, 255, 255, 255),
                    argb(0.20f, 255, 255, 255), argb(0.98f, 255, 0, 51), Color.rgb(255, 0, 51),
                    argb(0.14f, 255, 255, 255), argb(0.56f, 255, 0, 51), argb(0.36f, 255, 78, 69),
                    argb(0.46f, 166, 166, 173), argb(0.95f, 26, 26, 31),
                    0.62f,
                    17f, 16f, 8f, 11f,
                    BgStyle.YT_MUSIC, ArtStyle.YT_DISC, ButtonStyle.YT_PLAYER, ProgressStyle.YT_RED_BAR, EqStyle.YT_BARS
            ),
            // 13: Silver Palace (Victorian Steampunk Filigree)
            new AppTheme(
                    SILVER_PALACE, "Clockwork", false,
                    Color.rgb(16, 19, 28), 0.76f, 0.10f, 0.16f, 0.90f,
                    Color.rgb(214, 224, 238), Color.rgb(218, 178, 108),
                    argb(0.99f, 245, 247, 255), argb(0.84f, 199, 209, 230), argb(0.66f, 163, 176, 199),
                    argb(0.24f, 214, 224, 240),
                    argb(0.10f, 214, 224, 242), argb(0.36f, 214, 224, 242),
                    argb(0.18f, 214, 224, 242), argb(0.96f, 214, 224, 242), Color.rgb(235, 194, 117),
                    argb(0.36f, 235, 242, 255), argb(0.58f, 214, 224, 242), argb(0.44f, 219, 184, 112),
                    argb(0.48f, 199, 209, 230), argb(0.94f, 23, 28, 43),
                    0.62f,
                    16f, 14f, 6.5f, 9.5f,
                    BgStyle.SILVER_FILIGREE, ArtStyle.POCKET_WATCH, ButtonStyle.FILIGREE_MEDALLION, ProgressStyle.ORNATE_RAIL, EqStyle.SILVER_CHIMES
            ),
            // 14: Zenless Zone Zero (Street Acid-Lime & Orange)
            new AppTheme(
                    ZENLESS, "Hazard", false,
                    Color.rgb(20, 20, 22), 0.78f, 0.12f, 0.18f, 0.92f,
                    Color.rgb(216, 250, 0), Color.rgb(255, 85, 0),
                    argb(0.99f, 250, 252, 245), argb(0.84f, 199, 204, 191), argb(0.68f, 153, 158, 148),
                    argb(0.28f, 216, 250, 0),
                    argb(0.78f, 41, 41, 46), argb(0.42f, 216, 250, 0),
                    argb(0.72f, 61, 61, 66), argb(0.98f, 216, 250, 0), Color.rgb(255, 85, 0),
                    argb(0.28f, 216, 250, 0), argb(0.78f, 216, 250, 0), argb(0.62f, 255, 85, 0),
                    argb(0.52f, 216, 250, 0), argb(0.95f, 26, 26, 28),
                    0.48f,
                    14f, 14f, 6.5f, 9.5f,
                    BgStyle.ZZZ_STREET, ArtStyle.ZZZ_TAPE, ButtonStyle.ZZZ_CHUNKY, ProgressStyle.ZZZ_HAZARD, EqStyle.ZZZ_BLOCKS
            ),
            // 15: Honkai: Star Rail (Astral Express Gold & Cyan)
            new AppTheme(
                    STAR_RAIL, "Astral", false,
                    Color.rgb(11, 16, 34), 0.76f, 0.10f, 0.16f, 0.90f,
                    Color.rgb(244, 208, 120), Color.rgb(112, 196, 255),
                    argb(0.99f, 247, 250, 255), argb(0.86f, 194, 212, 242), argb(0.68f, 148, 168, 209),
                    argb(0.28f, 244, 208, 120),
                    argb(0.10f, 112, 196, 255), argb(0.38f, 244, 208, 120),
                    argb(0.20f, 112, 196, 255), argb(0.98f, 244, 208, 120), Color.rgb(255, 242, 199),
                    argb(0.34f, 244, 208, 120), argb(0.68f, 244, 208, 120), argb(0.52f, 112, 196, 255),
                    argb(0.50f, 244, 208, 120), argb(0.94f, 15, 23, 46),
                    0.66f,
                    17f, 16f, 8f, 11f,
                    BgStyle.ASTRAL_EXPRESS, ArtStyle.STELLAR_ORB, ButtonStyle.ASTRAL_GOLD, ProgressStyle.WARP_TRAIL, EqStyle.STARLIGHT_SPIKES
            ),
            // 16: Discord (Blurple & Dark Slate Client)
            new AppTheme(
                    DISCORD, "Lounge", false,
                    Color.rgb(43, 45, 49), 0.78f, 0.11f, 0.17f, 0.92f,
                    Color.rgb(88, 101, 242), Color.rgb(35, 165, 90),
                    argb(0.99f, 242, 243, 245), argb(0.90f, 181, 186, 193), argb(0.76f, 148, 155, 164),
                    argb(0.12f, 255, 255, 255),
                    argb(0.82f, 49, 51, 56), argb(0.10f, 255, 255, 255),
                    argb(0.72f, 78, 80, 88), argb(0.98f, 88, 101, 242), Color.WHITE,
                    argb(0.10f, 255, 255, 255), argb(0.62f, 88, 101, 242), argb(0.38f, 35, 165, 90),
                    argb(0.56f, 148, 155, 164), argb(0.96f, 30, 31, 34),
                    0.45f,
                    16f, 14f, 6.5f, 9f,
                    BgStyle.DISCORD_CLIENT, ArtStyle.DISCORD_AVATAR, ButtonStyle.DISCORD_FLAT, ProgressStyle.DISCORD_BAR, EqStyle.DISCORD_VOICE
            ),
            // 17: Minecraft (Grass Block, Deepslate Brick, Hotbar & XP Bar)
            new AppTheme(
                    MINECRAFT, "Voxel", false,
                    Color.rgb(24, 27, 31), 0.78f, 0.16f, 0.22f, 0.95f,
                    Color.rgb(86, 206, 78), Color.rgb(66, 214, 206),
                    argb(0.99f, 247, 250, 245), argb(0.90f, 194, 209, 199), argb(0.78f, 148, 163, 156),
                    argb(0.36f, 107, 128, 117),
                    argb(0.76f, 56, 64, 71), argb(0.88f, 15, 20, 18),
                    argb(0.86f, 20, 36, 23), argb(0.98f, 86, 206, 78), Color.rgb(143, 242, 117),
                    argb(0.34f, 133, 148, 143), argb(0.82f, 117, 185, 72), argb(0.44f, 66, 214, 206),
                    argb(0.56f, 168, 189, 176), argb(0.96f, 26, 31, 36),
                    0.18f,
                    1.5f, 1.5f, 1.0f, 1.5f,
                    BgStyle.MINECRAFT_GUI, ArtStyle.ITEM_SLOT, ButtonStyle.STONE_BLOCK, ProgressStyle.XP_BAR, EqStyle.PIXEL_BARS
            ),
            // 18: Warzone (Tactical Amber & UAV Green HUD)
            new AppTheme(
                    WARZONE, "Tactical", false,
                    Color.rgb(20, 24, 22), 0.78f, 0.12f, 0.18f, 0.92f,
                    Color.rgb(255, 158, 27), Color.rgb(57, 211, 83),
                    argb(0.99f, 242, 245, 240), argb(0.86f, 184, 194, 184), argb(0.70f, 138, 148, 140),
                    argb(0.28f, 255, 158, 27),
                    argb(0.74f, 41, 48, 43), argb(0.34f, 140, 153, 143),
                    argb(0.68f, 61, 71, 64), argb(0.98f, 255, 158, 27), Color.rgb(57, 211, 83),
                    argb(0.20f, 166, 179, 168), argb(0.66f, 255, 158, 27), argb(0.42f, 57, 211, 83),
                    argb(0.50f, 184, 194, 184), argb(0.95f, 23, 28, 26),
                    0.40f,
                    7f, 7f, 3.5f, 5f,
                    BgStyle.TACTICAL_HUD, ArtStyle.TAC_RETICLE, ButtonStyle.TAC_SWITCH, ProgressStyle.ARMOR_PLATES, EqStyle.RADAR_PING
            ),
            // 19: Prism (Bright life-sim frosted HUD with emerald crystal & mood bar)
            new AppTheme(
                    PRISM, "Prism", true,
                    Color.rgb(238, 246, 255), 0.68f, 0.14f, 0.20f, 0.88f,
                    Color.rgb(39, 214, 59), Color.rgb(24, 168, 240),
                    argb(0.96f, 18, 36, 56), argb(0.80f, 41, 69, 97), argb(0.68f, 61, 92, 122),
                    argb(0.22f, 41, 133, 199),
                    argb(0.68f, 255, 255, 255), argb(0.36f, 41, 163, 230),
                    argb(0.16f, 36, 87, 133), argb(0.98f, 39, 214, 59), Color.rgb(39, 214, 59),
                    argb(0.76f, 255, 255, 255), argb(0.52f, 39, 214, 59), argb(0.48f, 24, 168, 240),
                    argb(0.56f, 41, 69, 97), argb(0.92f, 20, 41, 61),
                    0.45f,
                    18f, 18f, 9.5f, 14f,
                    BgStyle.LIFE_HUD, ArtStyle.CRYSTAL_PORTRAIT, ButtonStyle.LIFE_BUBBLE, ProgressStyle.MOOD_BAR, EqStyle.MOOD_BARS
            ),
            // 20: Mythic (MLBB Mythical Glory: Obsidian-Violet, Blazing Gold & Crimson-Magenta)
            new AppTheme(
                    MYTHIC, "Mythic", false,
                    Color.rgb(17, 15, 30), 0.78f, 0.12f, 0.18f, 0.92f,
                    Color.rgb(255, 184, 48), Color.rgb(232, 56, 128),
                    argb(0.99f, 252, 245, 230), argb(0.84f, 235, 204, 219), argb(0.68f, 184, 158, 189),
                    argb(0.30f, 255, 184, 48),
                    argb(0.80f, 33, 26, 56), argb(0.48f, 255, 184, 48),
                    argb(0.86f, 23, 18, 43), argb(0.98f, 255, 184, 48), Color.rgb(232, 56, 128),
                    argb(0.32f, 255, 204, 92), argb(0.80f, 255, 184, 48), argb(0.62f, 232, 56, 128),
                    argb(0.56f, 235, 199, 143), argb(0.96f, 20, 15, 41),
                    0.42f,
                    16f, 14f, 6.5f, 9.5f,
                    BgStyle.MYTHIC_CREST, ArtStyle.HERO_FRAME, ButtonStyle.SKILL_HEX, ProgressStyle.MANA_BAR, EqStyle.MYTHIC_BLADES
            ),
            // 21: Miku (Hatsune Miku Vocaloid Stage — #39C5BB Teal-Cyan & #E12885 Magenta-Pink)
            new AppTheme(
                    MIKU, "Miku", false,
                    Color.rgb(14, 18, 28), 0.74f, 0.10f, 0.15f, 0.88f,
                    Color.rgb(57, 197, 187), Color.rgb(225, 40, 133),
                    argb(0.99f, 240, 255, 252), argb(0.84f, 168, 232, 228), argb(0.68f, 132, 186, 194),
                    argb(0.28f, 57, 197, 187),
                    argb(0.14f, 57, 197, 187), argb(0.42f, 57, 197, 187),
                    argb(0.22f, 168, 232, 228), argb(0.98f, 57, 197, 187), Color.rgb(225, 40, 133),
                    argb(0.28f, 128, 242, 234), argb(0.68f, 57, 197, 187), argb(0.56f, 225, 40, 133),
                    argb(0.52f, 168, 232, 228), argb(0.94f, 14, 22, 32),
                    0.72f,
                    18f, 18f, 9.5f, 12f,
                    BgStyle.VOCALOID_STAGE, ArtStyle.TWIN_RIBBON, ButtonStyle.MIKU_SYNTH, ProgressStyle.VOCALOID_PITCH, EqStyle.MIKU_BARS
            ),
            // 22: Teto (Kasane Teto — SynthV Burgundy/Crimson #E6325C & Brass/Baguette Gold #F5B841)
            new AppTheme(
                    TETO, "Teto", false,
                    Color.rgb(28, 12, 16), 0.74f, 0.09f, 0.15f, 0.88f,
                    Color.rgb(230, 50, 92), Color.rgb(245, 184, 65),
                    argb(0.99f, 255, 245, 235), argb(0.88f, 242, 209, 199), argb(0.74f, 199, 158, 153),
                    argb(0.34f, 245, 184, 65),
                    argb(0.78f, 46, 18, 28), argb(0.44f, 245, 184, 65),
                    argb(0.86f, 36, 15, 23), argb(0.98f, 230, 50, 92), Color.rgb(245, 184, 65),
                    argb(0.40f, 255, 230, 194), argb(0.78f, 245, 184, 65), argb(0.72f, 230, 50, 92),
                    argb(0.60f, 245, 204, 168), argb(0.95f, 36, 15, 23),
                    0.46f,
                    18f, 16f, 8.0f, 11f,
                    BgStyle.CHIMERA_STAGE, ArtStyle.TWIN_DRILLS, ButtonStyle.TETO_DRILL, ProgressStyle.UTAU_WAVE, EqStyle.TETO_DRILLS
            ),
            // 23: Neru (Akita Neru — 2007 Keitai Flip-Phone Signal Yellow #FFD60A & Amber #FF7A00)
            new AppTheme(
                    NERU, "Neru", false,
                    Color.rgb(16, 17, 20), 0.76f, 0.10f, 0.16f, 0.90f,
                    Color.rgb(255, 214, 10), Color.rgb(255, 122, 0),
                    argb(0.99f, 252, 252, 242), argb(0.88f, 230, 224, 189), argb(0.74f, 173, 173, 143),
                    argb(0.36f, 255, 214, 10),
                    argb(0.84f, 23, 26, 31), argb(0.54f, 255, 214, 10),
                    argb(0.88f, 18, 20, 26), argb(0.99f, 255, 214, 10), Color.rgb(255, 122, 0),
                    argb(0.44f, 255, 245, 158), argb(0.86f, 255, 214, 10), argb(0.70f, 255, 122, 0),
                    argb(0.62f, 245, 224, 117), argb(0.96f, 20, 23, 28),
                    0.44f,
                    14f, 12f, 5.5f, 8.5f,
                    BgStyle.NERU_PHONE, ArtStyle.SIDE_PONYTAIL, ButtonStyle.NERU_KEY, ProgressStyle.NERU_BEEP, EqStyle.NERU_SIGNAL
            ),
            // 24: Vergil (DMC 5 — Yamato Spectral Ice-Blue #4CC9FF, SDT Violet #9F72FF & Gold Tsuba)
            new AppTheme(
                    VERGIL, "Vergil", false,
                    Color.rgb(8, 12, 22), 0.76f, 0.11f, 0.16f, 0.91f,
                    Color.rgb(76, 201, 255), Color.rgb(159, 114, 255),
                    argb(0.99f, 242, 250, 255), argb(0.89f, 194, 224, 250), argb(0.74f, 140, 173, 209),
                    argb(0.34f, 76, 201, 255),
                    argb(0.82f, 13, 20, 38), argb(0.50f, 76, 201, 255),
                    argb(0.88f, 10, 15, 31), argb(0.99f, 76, 201, 255), Color.rgb(232, 199, 107),
                    argb(0.46f, 214, 242, 255), argb(0.86f, 76, 201, 255), argb(0.76f, 159, 114, 255),
                    argb(0.60f, 189, 224, 252), argb(0.96f, 10, 18, 33),
                    0.42f,
                    15f, 12f, 5.5f, 8.5f,
                    BgStyle.YAMATO_RIFT, ArtStyle.YAMATO_SLASH, ButtonStyle.YAMATO_HILT, ProgressStyle.JUDGMENT_CUT, EqStyle.MIRAGE_BLADES
            ),
            // 25: Dante (DMC 5 — Devil Trigger Crimson #E8223A, DSD Molten Gold #FF9224 & Gunmetal)
            new AppTheme(
                    DANTE, "Dante", false,
                    Color.rgb(20, 8, 11), 0.76f, 0.11f, 0.16f, 0.92f,
                    Color.rgb(232, 34, 58), Color.rgb(255, 146, 36),
                    argb(0.99f, 252, 245, 242), argb(0.88f, 235, 199, 191), argb(0.74f, 189, 148, 143),
                    argb(0.36f, 232, 34, 58),
                    argb(0.85f, 31, 11, 15), argb(0.54f, 232, 34, 58),
                    argb(0.90f, 20, 8, 10), argb(0.99f, 232, 34, 58), Color.rgb(255, 146, 36),
                    argb(0.44f, 235, 230, 235), argb(0.88f, 232, 34, 58), argb(0.78f, 255, 146, 36),
                    argb(0.62f, 240, 194, 184), argb(0.96f, 23, 10, 13),
                    0.44f,
                    16f, 13f, 6.0f, 9.0f,
                    BgStyle.REBELLION_HELL, ArtStyle.DEVIL_CREST, ButtonStyle.DEVIL_TRIGGER, ProgressStyle.STYLE_GAUGE, EqStyle.HELLFIRE_BARS
            ),
    };

    public static AppTheme of(int id) {
        if (id < 0 || id >= ALL.length) return ALL[0];
        return ALL[id];
    }
}
