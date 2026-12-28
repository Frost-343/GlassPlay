package com.frost343.spotifyglass;

import android.content.Context;
import android.content.SharedPreferences;

public class AppPrefs {
    private static final String PREF_NAME = "spotify_glass_prefs";

    public static final int SIZE_NANO = 0;   // 108 x 24 dp
    public static final int SIZE_MINI = 1;   // 126 x 28 dp (default)
    public static final int SIZE_NORMAL = 2; // 154 x 32 dp

    public static final int EDGE_LEFT = 0;
    public static final int EDGE_RIGHT = 1;

    public static final int FPS_ECO = 0;       // 12 / 7 / 3 fps
    public static final int FPS_BALANCED = 1;  // 30 / 22 / 20 / 4 fps (default)
    public static final int FPS_HIGH = 2;      // 60 / 45 / 30 / 5 fps

    private final SharedPreferences sp;

    public float opacity;
    public boolean adaptiveTint;
    public boolean lightGlass;
    public int themeId;
    public boolean edgeSnapEnabled;
    public boolean inEdgeMode;
    public int edgeSide;
    public boolean lockPosition;
    public boolean autoHideIdle;
    public int fpsMode;
    public int pillSize;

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
        adaptiveTint = sp.getBoolean("adaptiveTint", true);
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
        if (sp.contains("fpsMode")) {
            fpsMode = sp.getInt("fpsMode", FPS_BALANCED);
        } else {
            fpsMode = sp.getBoolean("highFps", true) ? FPS_BALANCED : FPS_ECO;
        }
        if (fpsMode < FPS_ECO || fpsMode > FPS_HIGH) {
            fpsMode = FPS_BALANCED;
        }
        pillSize = sp.getInt("pillSize", SIZE_MINI);
        if (pillSize < SIZE_NANO || pillSize > SIZE_NORMAL) {
            pillSize = SIZE_MINI;
        }

        hasPortPos = sp.getBoolean("hasPortPos", false);
        portX = sp.getInt("portX", 0);
        portY = sp.getInt("portY", 0);
        hasLandPos = sp.getBoolean("hasLandPos", false);
        landX = sp.getInt("landX", 0);
        landY = sp.getInt("landY", 0);
    }

    public void save() {
        lightGlass = (themeId == AppTheme.LIQUID_LIGHT);
        sp.edit()
                .putFloat("opacity", clamp(opacity, 0.10f, 0.95f))
                .putBoolean("adaptiveTint", adaptiveTint)
                .putBoolean("lightGlass", lightGlass)
                .putInt("themeId", themeId)
                .putBoolean("edgeSnapEnabled", edgeSnapEnabled)
                .putBoolean("inEdgeMode", inEdgeMode)
                .putInt("edgeSide", edgeSide)
                .putBoolean("lockPosition", lockPosition)
                .putBoolean("autoHideIdle", autoHideIdle)
                .putInt("fpsMode", fpsMode)
                .putInt("pillSize", pillSize)
                .putBoolean("hasPortPos", hasPortPos)
                .putInt("portX", portX)
                .putInt("portY", portY)
                .putBoolean("hasLandPos", hasLandPos)
                .putInt("landX", landX)
                .putInt("landY", landY)
                .apply();
    }

    public String pillSizeLabel() {
        switch (pillSize) {
            case SIZE_NANO:
                return "Nano";
            case SIZE_NORMAL:
                return "Normal";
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
            default:
                return 126f;
        }
    }

    public float pillHeightDp() {
        switch (pillSize) {
            case SIZE_NANO:
                return 24f;
            case SIZE_NORMAL:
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

    private static float clamp(float v, float min, float max) {
        return Math.max(min, Math.min(max, v));
    }
}
