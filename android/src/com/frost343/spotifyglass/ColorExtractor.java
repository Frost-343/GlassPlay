package com.frost343.spotifyglass;

import android.graphics.Bitmap;
import android.graphics.Color;

/**
 * Perceptual OKLab/OKLCH multi-role cover palette extractor and surface adapter.
 * Extracts primary accent, perceptually distinct secondary accent (OKLab delta-E),
 * atmospheric ambient background color, and achromatic B&W detection.
 */
public final class ColorExtractor {
    public static final int DEFAULT_ACCENT1 = Color.rgb(30, 215, 96);
    public static final int DEFAULT_ACCENT2 = Color.rgb(64, 165, 255);
    public static final int DEFAULT_AMBIENT = Color.rgb(20, 48, 42);

    private static final int HUE_BINS = 36;
    private static final float TAU = (float) (Math.PI * 2.0);

    public static final class CoverPalette {
        public final int primary;
        public final int secondary;
        public final int ambient;
        public final boolean isAchromatic;

        public CoverPalette(int primary, int secondary, int ambient, boolean isAchromatic) {
            this.primary = primary;
            this.secondary = secondary;
            this.ambient = ambient;
            this.isAchromatic = isAchromatic;
        }

        public static CoverPalette defaultPalette() {
            return new CoverPalette(DEFAULT_ACCENT1, DEFAULT_ACCENT2, DEFAULT_AMBIENT, false);
        }
    }

    private ColorExtractor() {}

    /**
     * Backwards-compatible dual-accent helper returning {primary, secondary}.
     */
    public static int[] extractDualPalette(Bitmap bmp) {
        CoverPalette p = extractCoverPalette(bmp);
        return new int[]{p.primary, p.secondary};
    }

    /**
     * High-detail perceptual cover palette extraction in OKLab/OKLCH space:
     * 1. Up to 48x48 spatial grid decoding with local edge-contrast saliency.
     * 2. Separate broad ambient field accumulation for smooth atmospheric glass tinting.
     * 3. 36-bin (10 deg) circularly smoothed OKLCH hue histogram + 4-iteration weighted OKLab K-Means.
     * 4. Perceptual OKLab delta-E selection for primary & secondary + clean monochrome B&W detection.
     */
    public static CoverPalette extractCoverPalette(Bitmap bmp) {
        if (bmp == null || bmp.isRecycled()) {
            return CoverPalette.defaultPalette();
        }
        int w = bmp.getWidth();
        int h = bmp.getHeight();
        if (w <= 0 || h <= 0) {
            return CoverPalette.defaultPalette();
        }

        int stepX = Math.max(1, w / 48);
        int stepY = Math.max(1, h / 48);
        int gw = (w + stepX - 1) / stepX;
        int gh = (h + stepY - 1) / stepY;
        int gridN = gw * gh;

        int[] pixels = new int[w * h];
        bmp.getPixels(pixels, 0, w, 0, 0, w, h);

        float[] gL = new float[gridN];
        float[] gA = new float[gridN];
        float[] gB = new float[gridN];
        boolean[] gValid = new boolean[gridN];

        int idx = 0;
        for (int gy = 0; gy < gh; gy++) {
            int row = Math.min(h - 1, gy * stepY) * w;
            for (int gx = 0; gx < gw; gx++) {
                int px = pixels[row + Math.min(w - 1, gx * stepX)];
                if (Color.alpha(px) > 52) {
                    float r = srgbToLinear(Color.red(px) / 255f);
                    float g = srgbToLinear(Color.green(px) / 255f);
                    float b = srgbToLinear(Color.blue(px) / 255f);
                    float l = (float) Math.cbrt(Math.max(0f, 0.41222147f * r + 0.53633255f * g + 0.051445995f * b));
                    float m = (float) Math.cbrt(Math.max(0f, 0.2119035f * r + 0.6806995f * g + 0.10739696f * b));
                    float s = (float) Math.cbrt(Math.max(0f, 0.08830246f * r + 0.28171885f * g + 0.6299787f * b));
                    gL[idx] = 0.21045426f * l + 0.7936178f * m - 0.004072047f * s;
                    gA[idx] = 1.9779985f * l - 2.4285922f * m + 0.4505937f * s;
                    gB[idx] = 0.025904037f * l + 0.78277177f * m - 0.80867577f * s;
                    gValid[idx] = true;
                }
                idx++;
            }
        }

        float[] rawBinW = new float[HUE_BINS];
        float[] binL = new float[HUE_BINS];
        float[] binA = new float[HUE_BINS];
        float[] binB = new float[HUE_BINS];

        float[] sL = new float[gridN];
        float[] sA = new float[gridN];
        float[] sB = new float[gridN];
        float[] sC = new float[gridN];
        float[] sW = new float[gridN];
        int sampleCount = 0;

        float ambL = 0f, ambA = 0f, ambB = 0f, ambW = 0f;
        float totalValid = 0f;
        float chromaValid = 0f;
        float weightedChromaSum = 0f;

        float halfW = Math.max(1f, gw * 0.5f);
        float halfH = Math.max(1f, gh * 0.5f);

        for (int gy = 0; gy < gh; gy++) {
            float ny = Math.abs((gy - halfH) / halfH);
            int rowOff = gy * gw;
            for (int gx = 0; gx < gw; gx++) {
                int gi = rowOff + gx;
                if (!gValid[gi]) continue;
                float l = gL[gi], a = gA[gi], b = gB[gi];
                float c = (float) Math.sqrt(a * a + b * b);
                totalValid += 1f;
                weightedChromaSum += c;

                // Local perceptual edge-contrast saliency
                float edge = 0f;
                int edgeN = 0;
                if (gx + 1 < gw && gValid[gi + 1]) {
                    edge += distLab(l, a, b, gL[gi + 1], gA[gi + 1], gB[gi + 1]);
                    edgeN++;
                }
                if (gy + 1 < gh && gValid[gi + gw]) {
                    edge += distLab(l, a, b, gL[gi + gw], gA[gi + gw], gB[gi + gw]);
                    edgeN++;
                }
                float saliency = edgeN > 0 ? Math.min(0.45f, edge / edgeN) : 0f;
                float nx = Math.abs((gx - halfW) / halfW);
                float radial = Math.min(1.2f, (float) Math.sqrt(nx * nx + ny * ny));

                // Ambient atmospheric accumulator (favors broader smooth regions)
                float smoothW = Math.max(0.25f, 1.15f - saliency * 1.4f);
                float ambLW = (l > 0.06f && l < 0.94f) ? 1.0f : 0.35f;
                float aw = smoothW * ambLW * (0.65f + c * 2.2f);
                ambL += l * aw;
                ambA += a * aw;
                ambB += b * aw;
                ambW += aw;

                // Chromatic focal samples
                if (c >= 0.042f && l >= 0.14f && l <= 0.95f) {
                    chromaValid += 1f;
                    float centerW = 1.24f - 0.30f * Math.min(1f, radial);
                    float lumW = Math.max(0.18f, 1f - Math.abs(l - 0.58f) * 1.35f);
                    float salW = 1f + saliency * 2.4f;
                    float weight = (float) Math.pow(c, 1.55) * lumW * centerW * salW;

                    float hueRad = hueRad(a, b);
                    int bi = Math.min(HUE_BINS - 1, Math.max(0, (int) Math.floor(hueRad / TAU * HUE_BINS)));
                    rawBinW[bi] += weight;
                    binL[bi] += l * weight;
                    binA[bi] += a * weight;
                    binB[bi] += b * weight;

                    sL[sampleCount] = l;
                    sA[sampleCount] = a;
                    sB[sampleCount] = b;
                    sC[sampleCount] = c;
                    sW[sampleCount] = weight;
                    sampleCount++;
                }
            }
        }

        if (totalValid < 1f) {
            return CoverPalette.defaultPalette();
        }

        float aL = ambW > 1e-4f ? ambL / ambW : 0.42f;
        float aA = ambW > 1e-4f ? ambA / ambW : 0f;
        float aB = ambW > 1e-4f ? ambB / ambW : 0f;

        // Clean monochrome / B&W cover detection (prevents JPEG noise from becoming fake neon)
        float chromaRatio = chromaValid / totalValid;
        float avgChroma = weightedChromaSum / totalValid;
        if (sampleCount == 0 || (chromaRatio < 0.035f && avgChroma < 0.020f)) {
            float baseL = clamp(aL, 0.28f, 0.78f);
            float tA = clamp(aA, -0.015f, 0.015f);
            float tB = clamp(aB, -0.015f, 0.015f);
            int p1 = oklabToRgbGamutSafe(clamp(baseL + 0.16f, 0.58f, 0.84f), tA, tB);
            int p2 = oklabToRgbGamutSafe(clamp(baseL - 0.06f, 0.42f, 0.70f), tA * 0.7f, tB * 0.7f);
            int amb = oklabToRgbGamutSafe(clamp(baseL, 0.22f, 0.55f), tA, tB);
            return new CoverPalette(p1, p2, amb, true);
        }

        // Circular 3-tap histogram smoothing [0.22, 0.56, 0.22]
        float[] smoothW = new float[HUE_BINS];
        for (int i = 0; i < HUE_BINS; i++) {
            int prev = (i + HUE_BINS - 1) % HUE_BINS;
            int next = (i + 1) % HUE_BINS;
            smoothW[i] = 0.22f * rawBinW[prev] + 0.56f * rawBinW[i] + 0.22f * rawBinW[next];
        }

        // Pick up to 5 well-separated hue seeds (>= 30 deg apart)
        float[] cL = new float[5];
        float[] cA = new float[5];
        float[] cB = new float[5];
        int[] seedBins = new int[5];
        int k = 0;
        boolean[] usedBin = new boolean[HUE_BINS];
        for (int pick = 0; pick < HUE_BINS && k < 5; pick++) {
            int bestBin = -1;
            float bestScore = 1e-4f;
            for (int i = 0; i < HUE_BINS; i++) {
                if (!usedBin[i] && rawBinW[i] > 1e-4f && smoothW[i] > bestScore) {
                    bestScore = smoothW[i];
                    bestBin = i;
                }
            }
            if (bestBin < 0) break;
            usedBin[bestBin] = true;
            boolean farEnough = true;
            for (int si = 0; si < k; si++) {
                int d = Math.abs(seedBins[si] - bestBin);
                if (Math.min(d, HUE_BINS - d) < 3) {
                    farEnough = false;
                    break;
                }
            }
            if (farEnough || k == 0) {
                float bw = rawBinW[bestBin];
                cL[k] = binL[bestBin] / bw;
                cA[k] = binA[bestBin] / bw;
                cB[k] = binB[bestBin] / bw;
                seedBins[k] = bestBin;
                k++;
            }
        }

        if (k == 0) {
            int fb = oklabToRgbGamutSafe(clamp(aL + 0.16f, 0.58f, 0.84f), clamp(aA, -0.02f, 0.02f), clamp(aB, -0.02f, 0.02f));
            return new CoverPalette(fb, fb, oklabToRgbGamutSafe(clamp(aL, 0.24f, 0.56f), aA, aB), false);
        }

        // 4-iteration weighted OKLab K-Means refinement
        float[] clusterW = new float[k];
        float[] clusterCSum = new float[k];
        float[] sumL = new float[k];
        float[] sumA = new float[k];
        float[] sumB = new float[k];

        for (int iter = 0; iter < 4; iter++) {
            for (int ci = 0; ci < k; ci++) {
                sumL[ci] = 0f;
                sumA[ci] = 0f;
                sumB[ci] = 0f;
                clusterW[ci] = 0f;
                clusterCSum[ci] = 0f;
            }
            for (int si = 0; si < sampleCount; si++) {
                float sl = sL[si], sa = sA[si], sb = sB[si], sw = sW[si];
                int best = 0;
                float bestD = Float.MAX_VALUE;
                for (int ci = 0; ci < k; ci++) {
                    float dl = sl - cL[ci];
                    float da = sa - cA[ci];
                    float db = sb - cB[ci];
                    float d = dl * dl + da * da + db * db;
                    if (d < bestD) {
                        bestD = d;
                        best = ci;
                    }
                }
                sumL[best] += sl * sw;
                sumA[best] += sa * sw;
                sumB[best] += sb * sw;
                clusterW[best] += sw;
                clusterCSum[best] += sC[si] * sw;
            }
            for (int ci = 0; ci < k; ci++) {
                if (clusterW[ci] > 1e-5f) {
                    cL[ci] = sumL[ci] / clusterW[ci];
                    cA[ci] = sumA[ci] / clusterW[ci];
                    cB[ci] = sumB[ci] / clusterW[ci];
                }
            }
        }

        // Rank clusters by visual prominence (weight * chroma presence)
        int[] order = new int[k];
        float[] scores = new float[k];
        int validClusters = 0;
        for (int ci = 0; ci < k; ci++) {
            if (clusterW[ci] > 1e-4f) {
                float avgC = clusterCSum[ci] / clusterW[ci];
                scores[ci] = clusterW[ci] * (0.75f + avgC * 2.5f);
                order[validClusters++] = ci;
            }
        }
        // Simple insertion sort (k <= 5)
        for (int i = 1; i < validClusters; i++) {
            int key = order[i];
            int j = i - 1;
            while (j >= 0 && scores[order[j]] < scores[key]) {
                order[j + 1] = order[j];
                j--;
            }
            order[j + 1] = key;
        }

        if (validClusters == 0) {
            int fb = oklabToRgbGamutSafe(clamp(aL, 0.48f, 0.76f), aA, aB);
            return new CoverPalette(fb, fb, oklabToRgbGamutSafe(clamp(aL, 0.24f, 0.56f), aA, aB), false);
        }

        int pIdx = order[0];
        float pL = cL[pIdx], pA = cA[pIdx], pB = cB[pIdx], pW = clusterW[pIdx];
        int primary = normalizeAccent(pL, pA, pB);

        // Select genuinely distinct secondary accent by perceptual OKLab delta-E
        int sIdx = -1;
        for (int i = 1; i < validClusters; i++) {
            int ci = order[i];
            if (distLab(pL, pA, pB, cL[ci], cA[ci], cB[ci]) >= 0.14f && clusterW[ci] >= pW * 0.11f) {
                sIdx = ci;
                break;
            }
        }
        if (sIdx < 0) {
            for (int i = 1; i < validClusters; i++) {
                int ci = order[i];
                if (distLab(pL, pA, pB, cL[ci], cA[ci], cB[ci]) >= 0.10f && clusterW[ci] >= pW * 0.06f) {
                    sIdx = ci;
                    break;
                }
            }
        }

        int secondary;
        if (sIdx >= 0) {
            secondary = normalizeAccent(cL[sIdx], cA[sIdx], cB[sIdx]);
        } else {
            // Harmonious +36 deg perceptual OKLCH companion
            float ph = hueRad(pA, pB) + (float) Math.toRadians(36.0);
            float pc = clamp((float) Math.sqrt(pA * pA + pB * pB) * 0.94f + 0.02f, 0.10f, 0.23f);
            float pl = clamp(pL + 0.05f, 0.56f, 0.80f);
            secondary = oklchToRgb(pl, pc, ph);
        }

        // Ambient atmospheric cover role
        float ambC = (float) Math.sqrt(aA * aA + aB * aB);
        int ambient;
        if (ambC >= 0.022f) {
            ambient = oklabToRgbGamutSafe(clamp(aL, 0.24f, 0.72f), aA * 1.05f, aB * 1.05f);
        } else {
            ambient = oklchToRgb(clamp(aL, 0.24f, 0.62f), 0.045f, hueRad(pA, pB));
        }

        return new CoverPalette(primary, secondary, ambient, false);
    }

    /**
     * Perceptually uniform OKLCH surface adaptation for dark vs. light glass.
     * Zero heap allocations (safe for hot paths).
     */
    public static int adaptForSurface(int color, boolean isLight) {
        float r = srgbToLinear(Color.red(color) / 255f);
        float g = srgbToLinear(Color.green(color) / 255f);
        float b = srgbToLinear(Color.blue(color) / 255f);
        float l_ = (float) Math.cbrt(Math.max(0f, 0.41222147f * r + 0.53633255f * g + 0.051445995f * b));
        float m_ = (float) Math.cbrt(Math.max(0f, 0.2119035f * r + 0.6806995f * g + 0.10739696f * b));
        float s_ = (float) Math.cbrt(Math.max(0f, 0.08830246f * r + 0.28171885f * g + 0.6299787f * b));
        float labL = 0.21045426f * l_ + 0.7936178f * m_ - 0.004072047f * s_;
        float labA = 1.9779985f * l_ - 2.4285922f * m_ + 0.4505937f * s_;
        float labB = 0.025904037f * l_ + 0.78277177f * m_ - 0.80867577f * s_;
        float c = (float) Math.sqrt(labA * labA + labB * labB);
        if (c < 0.022f) {
            float targetL = isLight ? clamp(labL, 0.38f, 0.56f) : clamp(labL, 0.64f, 0.82f);
            return oklabToRgbGamutSafe(targetL, labA * 0.6f, labB * 0.6f);
        }
        float h = hueRad(labA, labB);
        if (isLight) {
            return oklchToRgb(clamp(labL, 0.42f, 0.60f), clamp(c * 1.08f, 0.11f, 0.24f), h);
        } else {
            return oklchToRgb(clamp(labL, 0.64f, 0.80f), clamp(c * 1.06f, 0.12f, 0.25f), h);
        }
    }

    /**
     * Adapts an ambient cover color into a rich, low-glare atmospheric tone for glass backgrounds.
     * Zero heap allocations.
     */
    public static int adaptAmbient(int color, boolean isLight) {
        float r = srgbToLinear(Color.red(color) / 255f);
        float g = srgbToLinear(Color.green(color) / 255f);
        float b = srgbToLinear(Color.blue(color) / 255f);
        float l_ = (float) Math.cbrt(Math.max(0f, 0.41222147f * r + 0.53633255f * g + 0.051445995f * b));
        float m_ = (float) Math.cbrt(Math.max(0f, 0.2119035f * r + 0.6806995f * g + 0.10739696f * b));
        float s_ = (float) Math.cbrt(Math.max(0f, 0.08830246f * r + 0.28171885f * g + 0.6299787f * b));
        float labL = 0.21045426f * l_ + 0.7936178f * m_ - 0.004072047f * s_;
        float labA = 1.9779985f * l_ - 2.4285922f * m_ + 0.4505937f * s_;
        float labB = 0.025904037f * l_ + 0.78277177f * m_ - 0.80867577f * s_;
        float c = (float) Math.sqrt(labA * labA + labB * labB);
        float h = hueRad(labA, labB);
        if (isLight) {
            return oklchToRgb(clamp(labL, 0.76f, 0.91f), clamp(c * 0.55f, 0f, 0.11f), h);
        } else {
            return oklchToRgb(clamp(labL, 0.22f, 0.40f), clamp(c * 0.82f, 0f, 0.14f), h);
        }
    }

    private static int normalizeAccent(float l, float a, float b) {
        float c = (float) Math.sqrt(a * a + b * b);
        if (c < 0.02f) {
            return oklabToRgbGamutSafe(clamp(l, 0.58f, 0.78f), a, b);
        }
        float h = hueRad(a, b);
        return oklchToRgb(clamp(l, 0.54f, 0.78f), clamp(c * 1.14f + 0.025f, 0.11f, 0.25f), h);
    }

    private static float distLab(float l1, float a1, float b1, float l2, float a2, float b2) {
        float dl = l1 - l2;
        float da = a1 - a2;
        float db = b1 - b2;
        return (float) Math.sqrt(dl * dl + da * da + db * db);
    }

    private static float hueRad(float a, float b) {
        float h = (float) Math.atan2(b, a);
        return h < 0f ? (h + TAU) : h;
    }

    private static float srgbToLinear(float c) {
        c = clamp(c, 0f, 1f);
        return c <= 0.04045f ? (c / 12.92f) : (float) Math.pow((c + 0.055f) / 1.055f, 2.4);
    }

    private static float linearToSrgb(float c) {
        c = clamp(c, 0f, 1f);
        return c <= 0.0031308f ? (12.92f * c) : (1.055f * (float) Math.pow(c, 1.0 / 2.4) - 0.055f);
    }

    private static int oklchToRgb(float l, float c, float hRad) {
        return oklabToRgbGamutSafe(l, c * (float) Math.cos(hRad), c * (float) Math.sin(hRad));
    }

    private static int oklabToRgbGamutSafe(float l, float a, float b) {
        l = clamp(l, 0f, 1f);
        float l_ = l + 0.39633778f * a + 0.21580376f * b;
        float m_ = l - 0.105561346f * a - 0.06385417f * b;
        float s_ = l - 0.08948418f * a - 1.2914855f * b;
        float lc = l_ * l_ * l_;
        float mc = m_ * m_ * m_;
        float sc = s_ * s_ * s_;
        float r0 = 4.0767417f * lc - 3.3077116f * mc + 0.23096994f * sc;
        float g0 = -1.268438f * lc + 2.6097574f * mc - 0.34131938f * sc;
        float b0 = -0.0041960863f * lc - 0.7034186f * mc + 1.7076147f * sc;

        if (r0 >= -1e-4f && r0 <= 1.0001f && g0 >= -1e-4f && g0 <= 1.0001f && b0 >= -1e-4f && b0 <= 1.0001f) {
            return Color.rgb(
                    clamp255(linearToSrgb(r0) * 255f),
                    clamp255(linearToSrgb(g0) * 255f),
                    clamp255(linearToSrgb(b0) * 255f)
            );
        }

        // Binary search chroma compression preserving hue & lightness
        float lo = 0f, hi = 1f;
        for (int i = 0; i < 8; i++) {
            float mid = 0.5f * (lo + hi);
            float ma = a * mid;
            float mb = b * mid;
            float ll = l + 0.39633778f * ma + 0.21580376f * mb;
            float mm = l - 0.105561346f * ma - 0.06385417f * mb;
            float ss = l - 0.08948418f * ma - 1.2914855f * mb;
            float l3 = ll * ll * ll;
            float m3 = mm * mm * mm;
            float s3 = ss * ss * ss;
            float rr = 4.0767417f * l3 - 3.3077116f * m3 + 0.23096994f * s3;
            float gg = -1.268438f * l3 + 2.6097574f * m3 - 0.34131938f * s3;
            float bb = -0.0041960863f * l3 - 0.7034186f * m3 + 1.7076147f * s3;
            if (rr >= 0f && rr <= 1f && gg >= 0f && gg <= 1f && bb >= 0f && bb <= 1f) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        float fa = a * lo;
        float fb = b * lo;
        float ll = l + 0.39633778f * fa + 0.21580376f * fb;
        float mm = l - 0.105561346f * fa - 0.06385417f * fb;
        float ss = l - 0.08948418f * fa - 1.2914855f * fb;
        float l3 = ll * ll * ll;
        float m3 = mm * mm * mm;
        float s3 = ss * ss * ss;
        float rr = 4.0767417f * l3 - 3.3077116f * m3 + 0.23096994f * s3;
        float gg = -1.268438f * l3 + 2.6097574f * m3 - 0.34131938f * s3;
        float bb = -0.0041960863f * l3 - 0.7034186f * m3 + 1.7076147f * s3;
        return Color.rgb(
                clamp255(linearToSrgb(rr) * 255f),
                clamp255(linearToSrgb(gg) * 255f),
                clamp255(linearToSrgb(bb) * 255f)
        );
    }

    private static float clamp(float v, float min, float max) {
        return Math.max(min, Math.min(max, v));
    }

    private static int clamp255(float v) {
        return Math.max(0, Math.min(255, Math.round(v)));
    }
}
