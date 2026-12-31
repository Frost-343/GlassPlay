package com.frost343.spotifyglass.overlay;

import android.graphics.Color;

/**
 * Pure static math, color, alpha, and time-formatting helpers for the overlay renderer.
 */
public final class OverlayDrawUtils {
    private OverlayDrawUtils() {}

    public static String formatTime(long ms) {
        long total = Math.max(0L, ms / 1000L);
        long min = total / 60L;
        long sec = total % 60L;
        return sec < 10L ? (min + ":0" + sec) : (min + ":" + sec);
    }

    public static float clamp01(float v) {
        return Math.max(0f, Math.min(1f, v));
    }

    public static float lerp(float a, float b, float t) {
        return a + (b - a) * t;
    }

    public static float surfaceAlphaVal(float baseA, float op) {
        if (baseA <= 0.25f) return baseA;
        float opNorm = clamp01((op - 0.10f) / 0.85f);
        float minA = Math.min(baseA, baseA * 0.44f + 0.08f);
        return lerp(minA, baseA, opNorm);
    }

    public static int surfaceWithOp(int color, float op) {
        float a = Color.alpha(color) / 255f;
        if (a <= 0.25f) return color;
        return withAlpha(color, surfaceAlphaVal(a, op));
    }

    public static int rgba(int r, int g, int b, float a) {
        return Color.argb(Math.max(0, Math.min(255, Math.round(a * 255f))), r, g, b);
    }

    public static int withAlpha(int color, float a) {
        return Color.argb(
                Math.max(0, Math.min(255, Math.round(a * 255f))),
                Color.red(color),
                Color.green(color),
                Color.blue(color)
        );
    }

    public static int lerpColor(int c1, int c2, float t) {
        int r = Math.round(Color.red(c1) + (Color.red(c2) - Color.red(c1)) * t);
        int g = Math.round(Color.green(c1) + (Color.green(c2) - Color.green(c1)) * t);
        int b = Math.round(Color.blue(c1) + (Color.blue(c2) - Color.blue(c1)) * t);
        return Color.rgb(r, g, b);
    }

    public static int stepColor(int c1, int c2, float t) {
        int r = stepChannel(Color.red(c1), Color.red(c2), t);
        int g = stepChannel(Color.green(c1), Color.green(c2), t);
        int b = stepChannel(Color.blue(c1), Color.blue(c2), t);
        return Color.rgb(r, g, b);
    }

    private static int stepChannel(int cur, int target, float t) {
        int diff = target - cur;
        if (diff == 0) return target;
        int delta = Math.round(diff * t);
        if (delta == 0) delta = diff > 0 ? 1 : -1;
        return cur + delta;
    }
}
