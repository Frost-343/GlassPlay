package com.frost343.spotifyglass;

import android.content.Context;
import android.content.SharedPreferences;

public class AppPrefs {
    private static final String PREF_NAME = "spotify_glass_prefs";

    public static final int SIZE_NANO = 0;   // 108 x 24 dp
    public static final int SIZE_MINI = 1;   // 126 x 28 dp (default)
    public static final int SIZE_NORMAL = 2; // 154 x 32 dp
    public static final int SIZE_LARGE = 3;  // 192 x 32 dp (longer Pill, same height as Normal)

    public static final int TINT_OFF = 0;
    public static final int TINT_SUBTLE = 1;
    public static final int TINT_MEDIUM = 2;
    public static final int TINT_VIVID = 3;

    public static final float DEFAULT_CARD_W_DP = 234f;
    public static final float DEFAULT_CARD_H_DP = 114f;
    public static final float MIN_CARD_W_DP = 216f;
    public static final float MAX_CARD_W_DP = 320f;
    public static final float MIN_CARD_H_DP = 108f;
    public static final float MAX_CARD_H_DP = 166f;

    public static final int EDGE_LEFT = 0;
    public static final int EDGE_RIGHT = 1;

    public static final int FPS_ECO = 0;       // 12 / 7 / 3 fps
    public static final int FPS_BALANCED = 1;  // 30 / 22 / 20 / 4 fps (default)
    public static final int FPS_HIGH = 2;      // 60 / 45 / 30 / 5 fps

    private final SharedPreferences sp;

    public float opacity;
    public int tintLevel;
    public boolean adaptiveTint;
    public boolean lightGlass;
    public int themeId;
    public boolean edgeSnapEnabled;
    public boolean inEdgeMode;
    public int edgeSide;
    public boolean lockPosition;
    public boolean autoHideIdle;
    public boolean onlyMusicPlayers;
    public String lastPlayerPackage;
    public boolean widgetWanted;
    public int fpsMode;
    public int pillSize;
    public boolean pillControls;
    public float cardWidthDp;
    public float cardHeightDp;

    // Separate saved coordinates for Portrait vs Landscape (gaming)
    public int portX;
    public int portY;
    public boolean hasPortPos;
    public int landX;
    public int landY;
    public boolean hasLandPos;

    public AppPrefs(Context ctx) {
        sp = ctx.getApplicationContext().getSharedPreferences(PREF_NAME, Context.MODE_PRIVATE);
        reload();
    }

    public void reload() {
        opacity = clamp(sp.getFloat("opacity", 0.38f), 0.10f, 0.95f);
        if (sp.contains("tintLevel")) {
            tintLevel = sp.getInt("tintLevel", TINT_VIVID);
        } else {
            tintLevel = sp.getBoolean("adaptiveTint", true) ? TINT_VIVID : TINT_OFF;
        }
        if (tintLevel < TINT_OFF || tintLevel > TINT_VIVID) {
            tintLevel = TINT_VIVID;
        }
        adaptiveTint = (tintLevel != TINT_OFF);

        lightGlass = sp.getBoolean("lightGlass", false);
        if (sp.contains("themeId")) {
            themeId = sp.getInt("themeId", AppTheme.LIQUID_DARK);
        } else {
            themeId = lightGlass ? AppTheme.LIQUID_LIGHT : AppTheme.LIQUID_DARK;
        }
        if (themeId < 0 || themeId >= AppTheme.COUNT) {
            themeId = AppTheme.LIQUID_DARK;
        }
        lightGlass = (themeId == AppTheme.LIQUID_LIGHT);
        edgeSnapEnabled = sp.getBoolean("edgeSnapEnabled", true);
        inEdgeMode = sp.getBoolean("inEdgeMode", false);
        edgeSide = sp.getInt("edgeSide", EDGE_RIGHT);
        lockPosition = sp.getBoolean("lockPosition", false);
        autoHideIdle = sp.getBoolean("autoHideIdle", false);
        onlyMusicPlayers = sp.getBoolean("onlyMusicPlayers", false);
        lastPlayerPackage = sp.getString("lastPlayerPackage", "");
        widgetWanted = sp.getBoolean("widgetWanted", false);
        if (sp.contains("fpsMode")) {
            fpsMode = sp.getInt("fpsMode", FPS_BALANCED);
        } else {
            fpsMode = sp.getBoolean("highFps", true) ? FPS_BALANCED : FPS_ECO;
        }
        if (fpsMode < FPS_ECO || fpsMode > FPS_HIGH) {
            fpsMode = FPS_BALANCED;
        }
        pillSize = sp.getInt("pillSize", SIZE_MINI);
        if (pillSize < SIZE_NANO || pillSize > SIZE_LARGE) {
            pillSize = SIZE_MINI;
        }
        pillControls = sp.getBoolean("pillControls", true);
        cardWidthDp = clamp(sp.getFloat("cardWidthDp", DEFAULT_CARD_W_DP), MIN_CARD_W_DP, MAX_CARD_W_DP);
        cardHeightDp = clamp(sp.getFloat("cardHeightDp", DEFAULT_CARD_H_DP), MIN_CARD_H_DP, MAX_CARD_H_DP);

        hasPortPos = sp.getBoolean("hasPortPos", false);
        portX = sp.getInt("portX", 0);
        portY = sp.getInt("portY", 0);
        hasLandPos = sp.getBoolean("hasLandPos", false);
        landX = sp.getInt("landX", 0);
        landY = sp.getInt("landY", 0);
    }

    public void save() {
        lightGlass = (themeId == AppTheme.LIQUID_LIGHT);
        adaptiveTint = (tintLevel != TINT_OFF);
        sp.edit()
                .putFloat("opacity", clamp(opacity, 0.10f, 0.95f))
                .putInt("tintLevel", tintLevel)
                .putBoolean("adaptiveTint", adaptiveTint)
                .putBoolean("lightGlass", lightGlass)
                .putInt("themeId", themeId)
                .putBoolean("edgeSnapEnabled", edgeSnapEnabled)
                .putBoolean("inEdgeMode", inEdgeMode)
                .putInt("edgeSide", edgeSide)
                .putBoolean("lockPosition", lockPosition)
                .putBoolean("autoHideIdle", autoHideIdle)
                .putBoolean("onlyMusicPlayers", onlyMusicPlayers)
                .putString("lastPlayerPackage", lastPlayerPackage != null ? lastPlayerPackage : "")
                .putBoolean("widgetWanted", widgetWanted)
                .putInt("fpsMode", fpsMode)
                .putInt("pillSize", pillSize)
                .putBoolean("pillControls", pillControls)
                .putFloat("cardWidthDp", clamp(cardWidthDp, MIN_CARD_W_DP, MAX_CARD_W_DP))
                .putFloat("cardHeightDp", clamp(cardHeightDp, MIN_CARD_H_DP, MAX_CARD_H_DP))
                .putBoolean("hasPortPos", hasPortPos)
                .putInt("portX", portX)
                .putInt("portY", portY)
                .putBoolean("hasLandPos", hasLandPos)
                .putInt("landX", landX)
                .putInt("landY", landY)
                .apply();
    }

    public float tintBlend() {
        switch (tintLevel) {
            case TINT_SUBTLE:
                return 0.42f;
            case TINT_MEDIUM:
                return 0.78f;
            case TINT_VIVID:
                return 1.0f;
            default:
                return 0f;
        }
    }

    public String tintLevelLabel() {
        switch (tintLevel) {
            case TINT_SUBTLE:
                return "Sutil";
            case TINT_MEDIUM:
                return "Medio";
            case TINT_VIVID:
                return "Vivo";
            default:
                return "OFF";
        }
    }

    public String pillSizeLabel() {
        switch (pillSize) {
            case SIZE_NANO:
                return "Nano";
            case SIZE_NORMAL:
                return "Normal";
            case SIZE_LARGE:
                return "Grande";
            default:
                return "Mini";
        }
    }

    public String fpsModeLabel() {
        switch (fpsMode) {
            case FPS_ECO:
                return "Eco";
            case FPS_HIGH:
                return "Alto";
            default:
                return "Equilibrado";
        }
    }

    public String fpsModeShortLabel() {
        switch (fpsMode) {
            case FPS_ECO:
                return "Eco";
            case FPS_HIGH:
                return "Alto";
            default:
                return "Equil.";
        }
    }

    public float pillWidthDp() {
        switch (pillSize) {
            case SIZE_NANO:
                return 108f;
            case SIZE_NORMAL:
                return 154f;
            case SIZE_LARGE:
                return 192f;
            default:
                return 126f;
        }
    }

    public float pillHeightDp() {
        switch (pillSize) {
            case SIZE_NANO:
                return 24f;
            case SIZE_NORMAL:
            case SIZE_LARGE:
                return 32f;
            default:
                return 28f;
        }
    }

    public void savePosition(boolean landscape, int x, int y) {
        if (landscape) {
            landX = x;
            landY = y;
            hasLandPos = true;
        } else {
            portX = x;
            portY = y;
            hasPortPos = true;
        }
        save();
    }

    public void saveLastPlayerPackage(String pkg) {
        String clean = pkg != null ? pkg : "";
        if (clean.equals(lastPlayerPackage)) return;
        lastPlayerPackage = clean;
        sp.edit().putString("lastPlayerPackage", clean).apply();
    }

    private static float clamp(float v, float min, float max) {
        return Math.max(min, Math.min(max, v));
    }
}
