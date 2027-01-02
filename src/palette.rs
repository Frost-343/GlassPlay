//! Perceptual OKLab/OKLCH multi-role cover palette extraction and adaptation.
//!
//! Extracts four distinct visual roles from album artwork:
//! - `primary`: iconic focal/vibrant accent
//! - `secondary`: perceptually distinct companion accent (OKLab ΔE separation)
//! - `ambient`: atmospheric dominant background color (preserves moody/dark/pastel grounds)
//! - `highlight`: luminous specular highlight for rim bevels and high-frequency audio shimmer

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rgb {
    pub r: f32,
    pub g: f32,
    pub b: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CoverPalette {
    pub primary: Rgb,
    pub secondary: Rgb,
    pub ambient: Rgb,
    pub highlight: Rgb,
    pub is_achromatic: bool,
}

impl CoverPalette {
    pub fn from_accents(primary: Rgb, secondary: Rgb) -> Self {
        let ambient = primary.lerp_oklab(secondary, 0.22);
        let highlight = primary.lerp_oklab(Rgb::new(1.0, 1.0, 1.0), 0.30);
        Self {
            primary,
            secondary,
            ambient,
            highlight,
            is_achromatic: false,
        }
    }

    pub fn lerp_oklab(self, target: Self, t: f32) -> Self {
        Self {
            primary: self.primary.lerp_oklab(target.primary, t),
            secondary: self.secondary.lerp_oklab(target.secondary, t),
            ambient: self.ambient.lerp_oklab(target.ambient, t),
            highlight: self.highlight.lerp_oklab(target.highlight, t),
            is_achromatic: if t >= 0.5 {
                target.is_achromatic
            } else {
                self.is_achromatic
            },
        }
    }

    pub fn max_dist(self, other: Self) -> f32 {
        self.primary
            .dist(other.primary)
            .max(self.secondary.dist(other.secondary))
            .max(self.ambient.dist(other.ambient))
            .max(self.highlight.dist(other.highlight))
    }
}

impl Default for CoverPalette {
    fn default() -> Self {
        Self::from_accents(DEFAULT_ACCENT1, DEFAULT_ACCENT2)
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct Oklab {
    l: f32,
    a: f32,
    b: f32,
}

impl Oklab {
    #[inline]
    fn dist_sq(self, other: Self) -> f32 {
        let dl = self.l - other.l;
        let da = self.a - other.a;
        let db = self.b - other.b;
        dl * dl + da * da + db * db
    }

    #[inline]
    fn chroma(self) -> f32 {
        (self.a * self.a + self.b * self.b).sqrt()
    }

    #[inline]
    fn hue_rad(self) -> f32 {
        self.b.atan2(self.a).rem_euclid(std::f32::consts::TAU)
    }
}

#[inline]
fn srgb_to_linear(c: f32) -> f32 {
    let c = c.clamp(0.0, 1.0);
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

#[inline]
fn linear_to_srgb(c: f32) -> f32 {
    let c = c.clamp(0.0, 1.0);
    if c <= 0.0031308 {
        12.92 * c
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

#[inline]
fn rgb_to_oklab(rgb: Rgb) -> Oklab {
    let r = srgb_to_linear(rgb.r);
    let g = srgb_to_linear(rgb.g);
    let b = srgb_to_linear(rgb.b);

    let l = 0.41222147 * r + 0.53633255 * g + 0.051445995 * b;
    let m = 0.2119035 * r + 0.6806995 * g + 0.10739696 * b;
    let s = 0.08830246 * r + 0.28171885 * g + 0.6299787 * b;

    let l_ = l.max(0.0).cbrt();
    let m_ = m.max(0.0).cbrt();
    let s_ = s.max(0.0).cbrt();

    Oklab {
        l: 0.21045426 * l_ + 0.7936178 * m_ - 0.004072047 * s_,
        a: 1.9779985 * l_ - 2.4285922 * m_ + 0.4505937 * s_,
        b: 0.025904037 * l_ + 0.78277177 * m_ - 0.80867577 * s_,
    }
}

#[inline]
fn oklab_to_linear_rgb(lab: Oklab) -> (f32, f32, f32) {
    let l_ = lab.l + 0.39633778 * lab.a + 0.21580376 * lab.b;
    let m_ = lab.l - 0.105561346 * lab.a - 0.06385417 * lab.b;
    let s_ = lab.l - 0.08948418 * lab.a - 1.2914855 * lab.b;

    let l = l_ * l_ * l_;
    let m = m_ * m_ * m_;
    let s = s_ * s_ * s_;

    let r = 4.0767417 * l - 3.3077116 * m + 0.23096994 * s;
    let g = -1.268438 * l + 2.6097574 * m - 0.34131938 * s;
    let b = -0.0041960863 * l - 0.7034186 * m + 1.7076147 * s;
    (r, g, b)
}

/// Converts OKLab to sRGB while softly compressing out-of-gamut chroma along constant hue & lightness
/// (avoids harsh channel clipping and hue shifts on vivid colors).
fn oklab_to_rgb_gamut_safe(lab: Oklab) -> Rgb {
    let l = lab.l.clamp(0.0, 1.0);
    let (r0, g0, b0) = oklab_to_linear_rgb(Oklab { l, a: lab.a, b: lab.b });
    if (-1e-4..=1.0001).contains(&r0)
        && (-1e-4..=1.0001).contains(&g0)
        && (-1e-4..=1.0001).contains(&b0)
    {
        return Rgb {
            r: linear_to_srgb(r0),
            g: linear_to_srgb(g0),
            b: linear_to_srgb(b0),
        };
    }

    // Binary search chroma scale factor s in [0, 1] to stay strictly inside sRGB gamut
    let mut lo = 0.0f32;
    let mut hi = 1.0f32;
    for _ in 0..8 {
        let mid = 0.5 * (lo + hi);
        let (r, g, b) = oklab_to_linear_rgb(Oklab {
            l,
            a: lab.a * mid,
            b: lab.b * mid,
        });
        if (0.0..=1.0).contains(&r) && (0.0..=1.0).contains(&g) && (0.0..=1.0).contains(&b) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let (r, g, b) = oklab_to_linear_rgb(Oklab {
        l,
        a: lab.a * lo,
        b: lab.b * lo,
    });
    Rgb {
        r: linear_to_srgb(r),
        g: linear_to_srgb(g),
        b: linear_to_srgb(b),
    }
}

#[inline]
fn oklch_to_rgb(l: f32, c: f32, h_rad: f32) -> Rgb {
    oklab_to_rgb_gamut_safe(Oklab {
        l,
        a: c * h_rad.cos(),
        b: c * h_rad.sin(),
    })
}

impl Rgb {
    pub const fn new(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b }
    }

    pub const fn from_u8(r: u8, g: u8, b: u8) -> Self {
        Self {
            r: r as f32 / 255.0,
            g: g as f32 / 255.0,
            b: b as f32 / 255.0,
        }
    }

    pub fn lerp(self, target: Self, t: f32) -> Self {
        Self {
            r: self.r + (target.r - self.r) * t,
            g: self.g + (target.g - self.g) * t,
            b: self.b + (target.b - self.b) * t,
        }
    }

    /// Perceptually uniform interpolation in OKLab space (avoids muddy gray midpoints).
    pub fn lerp_oklab(self, target: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        if t <= 0.0005 {
            return self;
        }
        if t >= 0.9995 {
            return target;
        }
        let a = rgb_to_oklab(self);
        let b = rgb_to_oklab(target);
        oklab_to_rgb_gamut_safe(Oklab {
            l: a.l + (b.l - a.l) * t,
            a: a.a + (b.a - a.a) * t,
            b: a.b + (b.b - a.b) * t,
        })
    }

    pub fn dist(self, other: Self) -> f32 {
        (self.r - other.r).abs() + (self.g - other.g).abs() + (self.b - other.b).abs()
    }

    /// Perceptual lightness/chroma/hue nudge in OKLCH space (used for live audio-reactive tinting).
    pub fn shift_oklch(self, dl: f32, dc: f32, dh_deg: f32) -> Self {
        let lab = rgb_to_oklab(self);
        let c = lab.chroma();
        if c < 0.012 {
            return oklab_to_rgb_gamut_safe(Oklab {
                l: (lab.l + dl).clamp(0.08, 0.94),
                a: lab.a,
                b: lab.b,
            });
        }
        let h = lab.hue_rad() + dh_deg.to_radians();
        oklch_to_rgb((lab.l + dl).clamp(0.10, 0.94), (c + dc).clamp(0.0, 0.32), h)
    }

    /// Adjusts color contrast & chroma perceptually in OKLCH for dark vs. light themes.
    /// Unlike HSL, OKLCH lightness `L` is perceptually uniform across yellows, greens, and blues.
    pub fn adapt_for_surface(self, is_light: bool) -> Self {
        let lab = rgb_to_oklab(self);
        let c = lab.chroma();
        if c < 0.022 {
            // Preserve clean neutral/silver tones on monochrome covers without inventing fake hue
            let target_l = if is_light {
                lab.l.clamp(0.38, 0.56)
            } else {
                lab.l.clamp(0.64, 0.82)
            };
            return oklab_to_rgb_gamut_safe(Oklab {
                l: target_l,
                a: lab.a * 0.6,
                b: lab.b * 0.6,
            });
        }
        let h = lab.hue_rad();
        let (target_l, target_c) = if is_light {
            // Deep, saturated and legible against bright frosted glass (prevents invisible yellow)
            (lab.l.clamp(0.42, 0.60), (c * 1.08).clamp(0.11, 0.24))
        } else {
            // Luminous, vivid accents on dark glass (lifts dark indigo/crimson so they pop cleanly)
            (lab.l.clamp(0.64, 0.80), (c * 1.06).clamp(0.12, 0.25))
        };
        oklch_to_rgb(target_l, target_c, h)
    }

    /// Adapts an ambient background color into a rich, low-glare atmospheric tone for glass surfaces.
    pub fn adapt_ambient(self, is_light: bool) -> Self {
        let lab = rgb_to_oklab(self);
        let c = lab.chroma();
        let h = lab.hue_rad();
        if is_light {
            let l = lab.l.clamp(0.74, 0.90);
            let tc = (c * 0.55).clamp(0.0, 0.11);
            oklch_to_rgb(l, tc, h)
        } else {
            let l = lab.l.clamp(0.24, 0.44);
            let tc = (c * 0.78).clamp(0.0, 0.14);
            oklch_to_rgb(l, tc, h)
        }
    }
}

pub const DEFAULT_ACCENT1: Rgb = Rgb::from_u8(30, 215, 96);
pub const DEFAULT_ACCENT2: Rgb = Rgb::from_u8(64, 165, 255);

#[derive(Clone, Copy)]
struct Sample {
    lab: Oklab,
    chroma: f32,
    weight: f32,
}

/// High-detail perceptual cover palette extractor from premultiplied BGRA pixels.
///
/// Pipeline:
/// 1. Dense up-to-`64×64` spatial grid sampling with local edge-contrast saliency.
/// 2. Separate ambient field accumulation (broad, low-edge regions preserving moody/dark/pastel grounds).
/// 3. 36-bin (10°) OKLCH hue histogram with circular `[0.22, 0.56, 0.22]` smoothing to eliminate
///    bin-boundary splitting, followed by 4-iteration weighted OKLab K-Means refinement.
/// 4. Perceptual OKLab `ΔE` selection of `primary`, `secondary`, `ambient`, and `highlight` roles,
///    plus clean achromatic detection for monochrome/B&W artwork.
pub fn extract_cover_palette_from_bgra(bgra: &[u8], width: u32, height: u32) -> CoverPalette {
    let needed_bytes = (width as usize)
        .checked_mul(height as usize)
        .and_then(|px| px.checked_mul(4));
    if width == 0 || height == 0 || needed_bytes.is_none_or(|n| bgra.len() < n) {
        return CoverPalette::default();
    }

    let step_x = (width / 64).max(1);
    let step_y = (height / 64).max(1);
    let gw = width.div_ceil(step_x) as usize;
    let gh = height.div_ceil(step_y) as usize;

    // Decode sampled grid once into sRGB + OKLab
    let mut grid_lab = Vec::with_capacity(gw * gh);
    let mut grid_alpha = Vec::with_capacity(gw * gh);
    let mut y = 0u32;
    while y < height {
        let row = (y as usize) * (width as usize);
        let mut x = 0u32;
        while x < width {
            let idx = (row + (x as usize)) * 4;
            let a = bgra[idx + 3] as f32 / 255.0;
            if a > 0.2 {
                let inv_a = 1.0 / (a * 255.0);
                let rgb = Rgb {
                    r: (bgra[idx + 2] as f32 * inv_a).clamp(0.0, 1.0),
                    g: (bgra[idx + 1] as f32 * inv_a).clamp(0.0, 1.0),
                    b: (bgra[idx] as f32 * inv_a).clamp(0.0, 1.0),
                };
                grid_lab.push(rgb_to_oklab(rgb));
                grid_alpha.push(a);
            } else {
                grid_lab.push(Oklab::default());
                grid_alpha.push(0.0);
            }
            x += step_x;
        }
        y += step_y;
    }

    const HUE_BINS: usize = 36;
    let mut raw_bin_w = [0.0f32; HUE_BINS];
    let mut bin_l = [0.0f32; HUE_BINS];
    let mut bin_a = [0.0f32; HUE_BINS];
    let mut bin_b = [0.0f32; HUE_BINS];

    let mut samples = Vec::with_capacity(gw * gh / 2);

    // Separate ambient (broad background) & fallback accumulators
    let mut amb_l = 0.0f32;
    let mut amb_a = 0.0f32;
    let mut amb_b = 0.0f32;
    let mut amb_w = 0.0f32;

    let mut total_valid = 0.0f32;
    let mut chroma_valid = 0.0f32;
    let mut weighted_chroma_sum = 0.0f32;

    let half_w = (gw as f32 * 0.5).max(1.0);
    let half_h = (gh as f32 * 0.5).max(1.0);

    for gy in 0..gh {
        let ny = ((gy as f32 - half_h) / half_h).abs();
        for gx in 0..gw {
            let idx = gy * gw + gx;
            if grid_alpha[idx] <= 0.2 {
                continue;
            }
            let lab = grid_lab[idx];
            let c = lab.chroma();
            total_valid += 1.0;
            weighted_chroma_sum += c;

            // Local perceptual contrast (saliency): focal details stand out against neighbors
            let mut edge = 0.0f32;
            let mut edge_n = 0.0f32;
            if gx + 1 < gw && grid_alpha[idx + 1] > 0.2 {
                edge += lab.dist_sq(grid_lab[idx + 1]).sqrt();
                edge_n += 1.0;
            }
            if gy + 1 < gh && grid_alpha[idx + gw] > 0.2 {
                edge += lab.dist_sq(grid_lab[idx + gw]).sqrt();
                edge_n += 1.0;
            }
            let saliency = if edge_n > 0.0 {
                (edge / edge_n).min(0.45)
            } else {
                0.0
            };

            let nx = ((gx as f32 - half_w) / half_w).abs();
            let radial = (nx * nx + ny * ny).sqrt().min(1.2);

            // Ambient field favors smoother, non-clipped regions across the whole cover
            let smooth_w = (1.15 - saliency * 1.4).max(0.25);
            let amb_l_w = if lab.l > 0.06 && lab.l < 0.94 { 1.0 } else { 0.35 };
            let aw = smooth_w * amb_l_w * (0.65 + c * 2.2);
            amb_l += lab.l * aw;
            amb_a += lab.a * aw;
            amb_b += lab.b * aw;
            amb_w += aw;

            // Chromatic samples for focal accents (wider lightness tolerance than legacy HSL)
            if c >= 0.042 && (0.14..=0.95).contains(&lab.l) {
                chroma_valid += 1.0;
                let center_w = 1.24 - 0.30 * radial.min(1.0);
                // Prefer perceptually clear mid-to-bright tones while still keeping deep rich reds/blues
                let lum_w = (1.0 - (lab.l - 0.58).abs() * 1.35).max(0.18);
                // Boost high-saliency colorful details so small iconic accents aren't drowned out
                let saliency_w = 1.0 + saliency * 2.4;
                let w = c.powf(1.55) * lum_w * center_w * saliency_w;

                let bin = ((lab.hue_rad() / std::f32::consts::TAU * HUE_BINS as f32).floor()
                    as usize)
                    .min(HUE_BINS - 1);
                raw_bin_w[bin] += w;
                bin_l[bin] += lab.l * w;
                bin_a[bin] += lab.a * w;
                bin_b[bin] += lab.b * w;

                samples.push(Sample {
                    lab,
                    chroma: c,
                    weight: w,
                });
            }
        }
    }

    if total_valid < 1.0 {
        return CoverPalette::default();
    }

    let ambient_raw = if amb_w > 1e-4 {
        Oklab {
            l: amb_l / amb_w,
            a: amb_a / amb_w,
            b: amb_b / amb_w,
        }
    } else {
        Oklab {
            l: 0.42,
            a: 0.0,
            b: 0.0,
        }
    };

    // Detect truly achromatic / monochrome covers (prevents JPEG artifacts from becoming neon tints)
    let chroma_ratio = chroma_valid / total_valid;
    let avg_chroma = weighted_chroma_sum / total_valid;
    if samples.is_empty() || (chroma_ratio < 0.035 && avg_chroma < 0.020) {
        let base_l = ambient_raw.l.clamp(0.28, 0.78);
        // Preserve subtle warm/cool photographic tint if present
        let tint_a = ambient_raw.a.clamp(-0.015, 0.015);
        let tint_b = ambient_raw.b.clamp(-0.015, 0.015);
        let primary = oklab_to_rgb_gamut_safe(Oklab {
            l: (base_l + 0.16).clamp(0.58, 0.84),
            a: tint_a,
            b: tint_b,
        });
        let secondary = oklab_to_rgb_gamut_safe(Oklab {
            l: (base_l - 0.06).clamp(0.42, 0.70),
            a: tint_a * 0.7,
            b: tint_b * 0.7,
        });
        let ambient = oklab_to_rgb_gamut_safe(Oklab {
            l: base_l.clamp(0.22, 0.55),
            a: tint_a,
            b: tint_b,
        });
        let highlight = oklab_to_rgb_gamut_safe(Oklab {
            l: (base_l + 0.28).clamp(0.76, 0.94),
            a: tint_a * 0.5,
            b: tint_b * 0.5,
        });
        return CoverPalette {
            primary,
            secondary,
            ambient,
            highlight,
            is_achromatic: true,
        };
    }

    // Circularly smooth the 36-bin hue histogram so colors on bin boundaries reinforce cleanly
    let mut smooth_w = [0.0f32; HUE_BINS];
    for i in 0..HUE_BINS {
        let prev = (i + HUE_BINS - 1) % HUE_BINS;
        let next = (i + 1) % HUE_BINS;
        smooth_w[i] = 0.22 * raw_bin_w[prev] + 0.56 * raw_bin_w[i] + 0.22 * raw_bin_w[next];
    }

    // Find up to 5 well-separated hue seeds (local peaks >= 30 deg apart) for OKLab K-Means
    let mut bin_order: Vec<usize> = (0..HUE_BINS).filter(|&i| raw_bin_w[i] > 1e-4).collect();
    bin_order.sort_by(|&a, &b| {
        smooth_w[b]
            .partial_cmp(&smooth_w[a])
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let mut seeds: Vec<Oklab> = Vec::with_capacity(5);
    let mut seed_bins: Vec<usize> = Vec::with_capacity(5);
    for &b_idx in &bin_order {
        if seeds.len() >= 5 {
            break;
        }
        let far_enough = seed_bins.iter().all(|&sb| {
            let d = sb.abs_diff(b_idx);
            d.min(HUE_BINS - d) >= 3
        });
        if far_enough || seeds.is_empty() {
            let w = raw_bin_w[b_idx];
            seeds.push(Oklab {
                l: bin_l[b_idx] / w,
                a: bin_a[b_idx] / w,
                b: bin_b[b_idx] / w,
            });
            seed_bins.push(b_idx);
        }
    }

    // 4-iteration weighted OKLab K-Means refinement for crisp, un-muddied cluster centroids
    let k = seeds.len();
    if k == 0 {
        let base_l = ambient_raw.l.clamp(0.28, 0.78);
        let c = oklab_to_rgb_gamut_safe(Oklab {
            l: (base_l + 0.16).clamp(0.58, 0.84),
            a: ambient_raw.a.clamp(-0.02, 0.02),
            b: ambient_raw.b.clamp(-0.02, 0.02),
        });
        return CoverPalette::from_accents(c, c);
    }
    let mut centers = seeds;
    let mut cluster_w = vec![0.0f32; k];
    let mut cluster_chroma_sum = vec![0.0f32; k];

    for _ in 0..4 {
        let mut sum_l = vec![0.0f32; k];
        let mut sum_a = vec![0.0f32; k];
        let mut sum_b = vec![0.0f32; k];
        cluster_w.fill(0.0);
        cluster_chroma_sum.fill(0.0);

        for s in &samples {
            let mut best = 0usize;
            let mut best_d = f32::MAX;
            for (ci, c) in centers.iter().enumerate() {
                let d = s.lab.dist_sq(*c);
                if d < best_d {
                    best_d = d;
                    best = ci;
                }
            }
            sum_l[best] += s.lab.l * s.weight;
            sum_a[best] += s.lab.a * s.weight;
            sum_b[best] += s.lab.b * s.weight;
            cluster_w[best] += s.weight;
            cluster_chroma_sum[best] += s.chroma * s.weight;
        }

        for ci in 0..k {
            if cluster_w[ci] > 1e-5 {
                centers[ci] = Oklab {
                    l: sum_l[ci] / cluster_w[ci],
                    a: sum_a[ci] / cluster_w[ci],
                    b: sum_b[ci] / cluster_w[ci],
                };
            }
        }
    }

    // Rank refined clusters by perceptual visual prominence (weight * chroma presence)
    let mut ranked: Vec<(Oklab, f32, f32)> = (0..k)
        .filter(|&i| cluster_w[i] > 1e-4)
        .map(|i| {
            let avg_c = cluster_chroma_sum[i] / cluster_w[i];
            let score = cluster_w[i] * (0.75 + avg_c * 2.5);
            (centers[i], cluster_w[i], score)
        })
        .collect();
    ranked.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal));

    if ranked.is_empty() {
        let fallback = oklab_to_rgb_gamut_safe(Oklab {
            l: ambient_raw.l.clamp(0.48, 0.76),
            a: ambient_raw.a,
            b: ambient_raw.b,
        });
        return CoverPalette::from_accents(fallback, fallback);
    }

    let normalize_accent = |lab: Oklab| -> Rgb {
        let c = lab.chroma();
        if c < 0.02 {
            return oklab_to_rgb_gamut_safe(Oklab {
                l: lab.l.clamp(0.58, 0.78),
                a: lab.a,
                b: lab.b,
            });
        }
        let h = lab.hue_rad();
        let target_c = (c * 1.14 + 0.025).clamp(0.11, 0.25);
        let target_l = lab.l.clamp(0.54, 0.78);
        oklch_to_rgb(target_l, target_c, h)
    };

    let (primary_lab, primary_w, _) = ranked[0];
    let primary = normalize_accent(primary_lab);

    // Select a genuinely distinct secondary accent by perceptual OKLab ΔE + minimum presence
    let secondary_lab_opt = ranked
        .iter()
        .skip(1)
        .find(|&&(lab, w, _)| {
            let de = primary_lab.dist_sq(lab).sqrt();
            de >= 0.14 && w >= primary_w * 0.11
        })
        .or_else(|| {
            ranked
                .iter()
                .skip(1)
                .find(|&&(lab, w, _)| primary_lab.dist_sq(lab).sqrt() >= 0.10 && w >= primary_w * 0.06)
        })
        .map(|&(lab, _, _)| lab);

    let (secondary, secondary_lab) = if let Some(s_lab) = secondary_lab_opt {
        (normalize_accent(s_lab), s_lab)
    } else {
        // Monochromatic chromatic cover: synthesize a harmonious +36 deg perceptual OKLCH companion
        let h = primary_lab.hue_rad() + 36.0f32.to_radians();
        let c = (primary_lab.chroma() * 0.94 + 0.02).clamp(0.10, 0.23);
        let l = (primary_lab.l + 0.05).clamp(0.56, 0.80);
        let s_rgb = oklch_to_rgb(l, c, h);
        (s_rgb, rgb_to_oklab(s_rgb))
    };

    // Ambient role: true atmospheric cover color, gently stabilized so it never turns pure muddy grey
    let ambient = if ambient_raw.chroma() >= 0.022 {
        oklab_to_rgb_gamut_safe(Oklab {
            l: ambient_raw.l.clamp(0.24, 0.72),
            a: ambient_raw.a * 1.05,
            b: ambient_raw.b * 1.05,
        })
    } else {
        // Cover background is neutral (e.g., black/white) while foreground has vivid accent:
        // keep a tasteful low-chroma echo of primary rather than over-saturating the whole glass body
        let h = primary_lab.hue_rad();
        oklch_to_rgb(ambient_raw.l.clamp(0.24, 0.62), 0.045, h)
    };

    // Highlight role: brightest distinct chromatic cluster, or luminous lift of primary/secondary
    let highlight_lab_opt = ranked
        .iter()
        .filter(|&&(lab, w, _)| w >= primary_w * 0.08 && lab.l > primary_lab.l + 0.06)
        .max_by(|a, b| a.0.l.partial_cmp(&b.0.l).unwrap_or(std::cmp::Ordering::Equal))
        .map(|&(lab, _, _)| lab);

    let highlight = if let Some(h_lab) = highlight_lab_opt {
        oklch_to_rgb(
            h_lab.l.clamp(0.74, 0.90),
            (h_lab.chroma() * 1.05).clamp(0.09, 0.22),
            h_lab.hue_rad(),
        )
    } else {
        let base_h = if secondary_lab.l > primary_lab.l {
            secondary_lab
        } else {
            primary_lab
        };
        oklch_to_rgb(
            (base_h.l + 0.16).clamp(0.76, 0.90),
            (base_h.chroma() * 0.85).clamp(0.08, 0.20),
            base_h.hue_rad(),
        )
    };

    CoverPalette {
        primary,
        secondary,
        ambient,
        highlight,
        is_achromatic: false,
    }
}

/// Legacy wrapper returning `(primary, secondary)` from the perceptual extractor.
#[allow(dead_code)]
pub fn extract_dual_palette_from_bgra(bgra: &[u8], width: u32, height: u32) -> (Rgb, Rgb) {
    let p = extract_cover_palette_from_bgra(bgra, width, height);
    (p.primary, p.secondary)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_bgra(w: u32, h: u32, mut f: impl FnMut(u32, u32) -> (u8, u8, u8)) -> Vec<u8> {
        let mut buf = vec![0u8; (w * h * 4) as usize];
        for y in 0..h {
            for x in 0..w {
                let (r, g, b) = f(x, y);
                let i = ((y * w + x) * 4) as usize;
                buf[i] = b;
                buf[i + 1] = g;
                buf[i + 2] = r;
                buf[i + 3] = 255;
            }
        }
        buf
    }

    #[test]
    fn extracts_distinct_ambient_primary_and_secondary_from_rich_cover() {
        // Deep navy atmospheric ground with vibrant coral centerpiece and golden badge
        let img = make_bgra(64, 64, |x, y| {
            if (20..44).contains(&x) && (20..44).contains(&y) {
                (245, 72, 96) // coral red
            } else if (46..58).contains(&x) && (8..24).contains(&y) {
                (250, 198, 42) // vivid gold
            } else {
                (18, 32, 74) // deep navy background
            }
        });
        let p = extract_cover_palette_from_bgra(&img, 64, 64);
        assert!(!p.is_achromatic);
        // Ambient should lean blue (b > r)
        assert!(
            p.ambient.b > p.ambient.r,
            "expected navy ambient, got {:?}",
            p.ambient
        );
        // Primary and secondary must be clearly distinct in OKLab
        let de = rgb_to_oklab(p.primary)
            .dist_sq(rgb_to_oklab(p.secondary))
            .sqrt();
        assert!(de > 0.14, "expected distinct primary/secondary, dE={de}");
    }

    #[test]
    fn detects_small_neon_accent_on_dark_cover() {
        let img = make_bgra(64, 64, |x, y| {
            if (26..38).contains(&x) && (26..38).contains(&y) {
                (40, 235, 220) // bright cyan emblem (~3.5% area, high saliency)
            } else {
                (16, 16, 20) // near-black ground
            }
        });
        let p = extract_cover_palette_from_bgra(&img, 64, 64);
        assert!(!p.is_achromatic);
        assert!(
            p.primary.g > 0.55 && p.primary.b > 0.55 && p.primary.r < 0.55,
            "expected cyan primary, got {:?}",
            p.primary
        );
    }

    #[test]
    fn detects_achromatic_black_and_white_cover() {
        let img = make_bgra(64, 64, |x, y| {
            let v = if (x + y) % 8 < 4 { 220 } else { 28 };
            (v, v, v)
        });
        let p = extract_cover_palette_from_bgra(&img, 64, 64);
        assert!(p.is_achromatic, "expected achromatic cover detection");
        assert!(
            rgb_to_oklab(p.primary).chroma() < 0.03,
            "achromatic cover should not invent neon hue: {:?}",
            p.primary
        );
    }

    #[test]
    fn oklab_lerp_preserves_vibrancy_between_opposites() {
        let red = Rgb::from_u8(235, 55, 70);
        let cyan = Rgb::from_u8(40, 210, 230);
        let mid_oklab = red.lerp_oklab(cyan, 0.5);
        let mid_srgb = red.lerp(cyan, 0.5);
        // OKLab midpoint should maintain noticeably higher perceptual lightness/clarity
        assert!(rgb_to_oklab(mid_oklab).l >= rgb_to_oklab(mid_srgb).l - 0.02);
    }

    #[test]
    fn surface_adaptation_keeps_yellow_readable_on_light_and_blue_on_dark() {
        let yellow = Rgb::from_u8(255, 245, 90);
        let adapted_light = yellow.adapt_for_surface(true);
        assert!(
            rgb_to_oklab(adapted_light).l <= 0.62,
            "light-surface yellow should darken for legibility: {:?}",
            adapted_light
        );

        let deep_blue = Rgb::from_u8(20, 45, 210);
        let adapted_dark = deep_blue.adapt_for_surface(false);
        assert!(
            rgb_to_oklab(adapted_dark).l >= 0.60,
            "dark-surface blue should lift perceptually: {:?}",
            adapted_dark
        );
    }
}
