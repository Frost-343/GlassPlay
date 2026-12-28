package com.frost343.spotifyglass;

import android.graphics.Bitmap;
import android.graphics.Color;

/**
 * Dual-tone vibrant cover color extractor using 12-hue HSL bucket clustering.
 * Mirrors the desktop Rust implementation for identical Liquid Glass refraction.
 */
public final class ColorExtractor {
    public static final int DEFAULT_ACCENT1 = Color.rgb(30, 215, 96);
    public static final int DEFAULT_ACCENT2 = Color.rgb(64, 165, 255);

    private ColorExtractor() {}

    public static int[] extractDualPalette(Bitmap bmp) {
        if (bmp == null || bmp.isRecycled()) {
            return new int[]{DEFAULT_ACCENT1, DEFAULT_ACCENT2};
        }
        int w = bmp.getWidth();
        int h = bmp.getHeight();
        if (w <= 0 || h <= 0) {
            return new int[]{DEFAULT_ACCENT1, DEFAULT_ACCENT2};
        }

        float[] bR = new float[12];
        float[] bG = new float[12];
        float[] bB = new float[12];
        float[] bW = new float[12];

        float fallbackR = 0f, fallbackG = 0f, fallbackB = 0f, fallbackN = 0f;
        int stepX = Math.max(1, w / 24);
        int stepY = Math.max(1, h / 24);

        for (int y = 0; y < h; y += stepY) {
            for (int x = 0; x < w; x += stepX) {
                int px = bmp.getPixel(x, y);
                int a = Color.alpha(px);
                if (a < 52) continue;

                int r = Color.red(px);
                int g = Color.green(px);
                int b = Color.blue(px);
                fallbackR += r;
                fallbackG += g;
                fallbackB += b;
                fallbackN += 1f;

                float rn = r / 255f;
                float gn = g / 255f;
                float bn = b / 255f;
                float max = Math.max(rn, Math.max(gn, bn));
                float min = Math.min(rn, Math.min(gn, bn));
                float d = max - min;
                float l = (max + min) * 0.5f;
                float s = (d == 0f) ? 0f : d / Math.max(1e-4f, 1f - Math.abs(2f * l - 1f));

                if (s >= 0.14f && l >= 0.08f && l <= 0.94f) {
                    float hue = 0f;
                    if (d > 0f) {
                        if (Math.abs(max - rn) < 1e-5f) {
                            hue = ((gn - bn) / d) % 6f;
                            if (hue < 0f) hue += 6f;
                        } else if (Math.abs(max - gn) < 1e-5f) {
                            hue = (bn - rn) / d + 2f;
                        } else {
                            hue = (rn - gn) / d + 4f;
                        }
                        hue = (hue * 60f + 360f) % 360f;
                    }
                    int bi = Math.min(11, Math.max(0, (int) Math.floor(hue / 30f)));
                    float weight = (float) Math.pow(s, 1.8) * (1f - Math.abs(l - 0.52f) * 1.15f);
                    if (weight > 0f) {
                        bR[bi] += r * weight;
                        bG[bi] += g * weight;
                        bB[bi] += b * weight;
                        bW[bi] += weight;
                    }
                }
            }
        }

        // Find top two hue buckets at least 2 buckets apart
        int best1 = -1;
        float bestW1 = 0.05f;
        for (int i = 0; i < 12; i++) {
            if (bW[i] > bestW1) {
                bestW1 = bW[i];
                best1 = i;
            }
        }

        if (best1 >= 0) {
            int c1 = normalizeColor(bR[best1] / bW[best1], bG[best1] / bW[best1], bB[best1] / bW[best1]);
            int best2 = -1;
            float bestW2 = 0.05f;
            for (int i = 0; i < 12; i++) {
                int dist = Math.abs(i - best1);
                dist = Math.min(dist, 12 - dist);
                if (dist >= 2 && bW[i] > bestW2) {
                    bestW2 = bW[i];
                    best2 = i;
                }
            }
            if (best2 < 0) {
                for (int i = 0; i < 12; i++) {
                    if (i != best1 && bW[i] > bestW2) {
                        bestW2 = bW[i];
                        best2 = i;
                    }
                }
            }
            int c2 = (best2 >= 0)
                    ? normalizeColor(bR[best2] / bW[best2], bG[best2] / bW[best2], bB[best2] / bW[best2])
                    : c1;
            return new int[]{c1, c2};
        }

        if (fallbackN > 0f) {
            int c = normalizeColor(fallbackR / fallbackN, fallbackG / fallbackN, fallbackB / fallbackN);
            return new int[]{c, c};
        }
        return new int[]{DEFAULT_ACCENT1, DEFAULT_ACCENT2};
    }

    private static int normalizeColor(float r, float g, float b) {
        float maxC = Math.max(1f, Math.max(r, Math.max(g, b)));
        float minC = Math.min(r, Math.min(g, b));
        float avg = (r + g + b) / 3f;
        float satBoost = 1.25f;
        float nr = avg + (r - avg) * satBoost;
        float ng = avg + (g - avg) * satBoost;
        float nb = avg + (b - avg) * satBoost;
        float maxN = Math.max(1f, Math.max(nr, Math.max(ng, nb)));
        float lift = Math.max(1f, 185f / maxN);

        if (maxC - minC < 12f) {
            float grayLift = Math.max(1f, 185f / maxC);
            return Color.rgb(clamp255(r * grayLift), clamp255(g * grayLift), clamp255(b * grayLift));
        }
        return Color.rgb(clamp255(nr * lift), clamp255(ng * lift), clamp255(nb * lift));
    }

    private static int clamp255(float v) {
        return Math.max(0, Math.min(255, Math.round(v)));
    }
}
