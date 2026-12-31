package com.frost343.spotifyglass;

import android.graphics.Bitmap;
import android.graphics.Color;

/**
 * Dual-tone vibrant cover color extractor using center-weighted 36x36 sampling
 * with 24-hue (15 deg) HSL bucket clustering, harmonious secondary synthesis,
 * and surface contrast adaptation.
 */
public final class ColorExtractor {
    public static final int DEFAULT_ACCENT1 = Color.rgb(30, 215, 96);
    public static final int DEFAULT_ACCENT2 = Color.rgb(64, 165, 255);

    private static final int BUCKETS = 24;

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

        float[] bR = new float[BUCKETS];
        float[] bG = new float[BUCKETS];
        float[] bB = new float[BUCKETS];
        float[] bW = new float[BUCKETS];

        float fallbackR = 0f, fallbackG = 0f, fallbackB = 0f, fallbackN = 0f;
        int stepX = Math.max(1, w / 36);
        int stepY = Math.max(1, h / 36);
        float invW = 1f / Math.max(1, w);
        float invH = 1f / Math.max(1, h);

        for (int y = 0; y < h; y += stepY) {
            float ny = (y + 0.5f) * invH - 0.5f;
            for (int x = 0; x < w; x += stepX) {
                int px = bmp.getPixel(x, y);
                int a = Color.alpha(px);
                if (a < 52) continue;

                float nx = (x + 0.5f) * invW - 0.5f;
                // Center-weighted Gaussian-like falloff (edges keep 45% weight)
                float dist2 = nx * nx + ny * ny;
                float spatialW = Math.max(0.45f, 1.15f - dist2 * 1.4f);

                int r = Color.red(px);
                int g = Color.green(px);
                int b = Color.blue(px);
                fallbackR += r * spatialW;
                fallbackG += g * spatialW;
                fallbackB += b * spatialW;
                fallbackN += spatialW;

                float rn = r / 255f;
                float gn = g / 255f;
                float bn = b / 255f;
                float max = Math.max(rn, Math.max(gn, bn));
                float min = Math.min(rn, Math.min(gn, bn));
                float d = max - min;
                float l = (max + min) * 0.5f;
                float s = (d == 0f) ? 0f : d / Math.max(1e-4f, 1f - Math.abs(2f * l - 1f));

                if (s >= 0.12f && l >= 0.07f && l <= 0.94f) {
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
                    int bi = Math.min(BUCKETS - 1, Math.max(0, (int) Math.floor(hue / (360f / BUCKETS))));
                    float lumW = Math.max(0.08f, 1f - Math.abs(l - 0.50f) * 1.25f);
                    float weight = spatialW * (float) Math.pow(s, 1.65) * lumW;
                    if (weight > 0f) {
                        bR[bi] += r * weight;
                        bG[bi] += g * weight;
                        bB[bi] += b * weight;
                        bW[bi] += weight;
                    }
                }
            }
        }

        // Smooth circular 3-tap bucket weighting to locate true peak hue
        int best1 = -1;
        float bestScore1 = 0.04f;
        for (int i = 0; i < BUCKETS; i++) {
            int prev = (i + BUCKETS - 1) % BUCKETS;
            int next = (i + 1) % BUCKETS;
            float score = bW[i] + 0.35f * (bW[prev] + bW[next]);
            if (bW[i] > 0.02f && score > bestScore1) {
                bestScore1 = score;
                best1 = i;
            }
        }

        if (best1 >= 0) {
            int c1 = normalizeHslColor(bR[best1] / bW[best1], bG[best1] / bW[best1], bB[best1] / bW[best1]);
            int best2 = -1;
            float bestW2 = bW[best1] * 0.14f;
            // Prefer distinct secondary hue at least 45 deg (3 buckets) away
            for (int i = 0; i < BUCKETS; i++) {
                int dist = Math.abs(i - best1);
                dist = Math.min(dist, BUCKETS - dist);
                if (dist >= 3 && bW[i] > bestW2) {
                    bestW2 = bW[i];
                    best2 = i;
                }
            }
            if (best2 < 0) {
                float minW = bW[best1] * 0.22f;
                for (int i = 0; i < BUCKETS; i++) {
                    int dist = Math.abs(i - best1);
                    dist = Math.min(dist, BUCKETS - dist);
                    if (dist >= 2 && bW[i] > minW) {
                        minW = bW[i];
                        best2 = i;
                    }
                }
            }
            int c2 = (best2 >= 0)
                    ? normalizeHslColor(bR[best2] / bW[best2], bG[best2] / bW[best2], bB[best2] / bW[best2])
                    : synthesizeHarmoniousSecondary(c1);
            return new int[]{c1, c2};
        }

        if (fallbackN > 0f) {
            int c1 = normalizeHslColor(fallbackR / fallbackN, fallbackG / fallbackN, fallbackB / fallbackN);
            return new int[]{c1, synthesizeHarmoniousSecondary(c1)};
        }
        return new int[]{DEFAULT_ACCENT1, DEFAULT_ACCENT2};
    }

    /**
     * Adapts an extracted accent color for comfortable legibility on light vs dark glass.
     * Zero heap allocations (safe for per-frame use).
     */
    public static int adaptForSurface(int color, boolean isLight) {
        float rn = Color.red(color) / 255f;
        float gn = Color.green(color) / 255f;
        float bn = Color.blue(color) / 255f;
        float max = Math.max(rn, Math.max(gn, bn));
        float min = Math.min(rn, Math.min(gn, bn));
        float d = max - min;
        float l = (max + min) * 0.5f;
        float s = (d < 1e-5f) ? 0f : d / Math.max(1e-4f, 1f - Math.abs(2f * l - 1f));
        float h = 0f;
        if (d >= 1e-5f) {
            if (Math.abs(max - rn) < 1e-5f) {
                h = ((gn - bn) / d) % 6f;
                if (h < 0f) h += 6f;
            } else if (Math.abs(max - gn) < 1e-5f) {
                h = (bn - rn) / d + 2f;
            } else {
                h = (rn - gn) / d + 4f;
            }
            h = (h * 60f + 360f) % 360f;
        }
        if (isLight) {
            s = clamp(s * 1.05f, s < 0.08f ? s : 0.40f, 0.88f);
            l = clamp(l, 0.34f, 0.52f);
        } else {
            s = clamp(s, s < 0.08f ? s : 0.44f, 0.94f);
            l = clamp(l, 0.50f, 0.72f);
        }
        return hslToRgb(h, s, l);
    }

    private static int synthesizeHarmoniousSecondary(int c1) {
        float[] hsl = rgbToHsl(Color.red(c1), Color.green(c1), Color.blue(c1));
        float h = (hsl[0] + 38f) % 360f;
        float s = clamp(hsl[1] * 0.94f, hsl[1] < 0.08f ? hsl[1] : 0.36f, 0.90f);
        float l = clamp(hsl[2] + (hsl[2] < 0.56f ? 0.08f : -0.08f), 0.42f, 0.74f);
        return hslToRgb(h, s, l);
    }

    private static int normalizeHslColor(float r, float g, float b) {
        float[] hsl = rgbToHsl(r, g, b);
        float h = hsl[0];
        float s = hsl[1];
        float l = hsl[2];
        if (s < 0.08f) {
            // Preserve crisp grayscale/monochrome covers
            float lum = clamp(l, 0.58f, 0.82f);
            return hslToRgb(h, s, lum);
        }
        s = clamp(s * 1.18f, 0.42f, 0.92f);
        l = clamp(l, 0.48f, 0.70f);
        return hslToRgb(h, s, l);
    }

    private static float[] rgbToHsl(float r, float g, float b) {
        float rn = clamp(r / 255f, 0f, 1f);
        float gn = clamp(g / 255f, 0f, 1f);
        float bn = clamp(b / 255f, 0f, 1f);
        float max = Math.max(rn, Math.max(gn, bn));
        float min = Math.min(rn, Math.min(gn, bn));
        float d = max - min;
        float l = (max + min) * 0.5f;
        float s = (d < 1e-5f) ? 0f : d / Math.max(1e-4f, 1f - Math.abs(2f * l - 1f));
        float h = 0f;
        if (d >= 1e-5f) {
            if (Math.abs(max - rn) < 1e-5f) {
                h = ((gn - bn) / d) % 6f;
                if (h < 0f) h += 6f;
            } else if (Math.abs(max - gn) < 1e-5f) {
                h = (bn - rn) / d + 2f;
            } else {
                h = (rn - gn) / d + 4f;
            }
            h = (h * 60f + 360f) % 360f;
        }
        return new float[]{h, s, l};
    }

    private static int hslToRgb(float h, float s, float l) {
        float c = (1f - Math.abs(2f * l - 1f)) * s;
        float hp = ((h % 360f) + 360f) % 360f / 60f;
        float x = c * (1f - Math.abs((hp % 2f) - 1f));
        float r1 = 0f, g1 = 0f, b1 = 0f;
        if (hp < 1f) { r1 = c; g1 = x; }
        else if (hp < 2f) { r1 = x; g1 = c; }
        else if (hp < 3f) { g1 = c; b1 = x; }
        else if (hp < 4f) { g1 = x; b1 = c; }
        else if (hp < 5f) { r1 = x; b1 = c; }
        else { r1 = c; b1 = x; }
        float m = l - c * 0.5f;
        return Color.rgb(clamp255((r1 + m) * 255f), clamp255((g1 + m) * 255f), clamp255((b1 + m) * 255f));
    }

    private static float clamp(float v, float min, float max) {
        return Math.max(min, Math.min(max, v));
    }

    private static int clamp255(float v) {
        return Math.max(0, Math.min(255, Math.round(v)));
    }
}
