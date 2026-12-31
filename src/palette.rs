#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rgb {
    pub r: f32,
    pub g: f32,
    pub b: f32,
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

    pub fn dist(self, other: Self) -> f32 {
        (self.r - other.r).abs() + (self.g - other.g).abs() + (self.b - other.b).abs()
    }

    /// Adjusts color contrast & saturation cleanly for dark vs. light themes.
    pub fn adapt_for_surface(self, is_light: bool) -> Self {
        let (h, s, l) = rgb_to_hsl(self.r, self.g, self.b);
        let (target_s, target_l) = if is_light {
            // Keep light-theme accents rich and readable (avoid pale white-on-white washout)
            (s.clamp(0.45, 0.90), l.clamp(0.32, 0.52))
        } else {
            // Keep dark-theme accents luminous without garish neon clipping
            (s.clamp(0.48, 0.92), l.clamp(0.48, 0.70))
        };
        let (r, g, b) = hsl_to_rgb(h, target_s, target_l);
        Self { r, g, b }
    }
}

pub const DEFAULT_ACCENT1: Rgb = Rgb::from_u8(30, 215, 96);
pub const DEFAULT_ACCENT2: Rgb = Rgb::from_u8(64, 165, 255);

fn rgb_to_hsl(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let l = (max + min) * 0.5;
    if d <= 1e-5 {
        return (0.0, 0.0, l);
    }
    let s = d / (1.0 - (2.0 * l - 1.0).abs()).max(1e-4);
    let h = if (max - r).abs() < 1e-5 {
        ((g - b) / d).rem_euclid(6.0)
    } else if (max - g).abs() < 1e-5 {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    ((h * 60.0 + 360.0).rem_euclid(360.0), s.clamp(0.0, 1.0), l.clamp(0.0, 1.0))
}

fn hsl_to_rgb(h: f32, s: f32, l: f32) -> (f32, f32, f32) {
    if s <= 1e-5 {
        return (l, l, l);
    }
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let hp = (h.rem_euclid(360.0)) / 60.0;
    let x = c * (1.0 - (hp % 2.0 - 1.0).abs());
    let (r1, g1, b1) = match hp as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = l - c * 0.5;
    (
        (r1 + m).clamp(0.0, 1.0),
        (g1 + m).clamp(0.0, 1.0),
        (b1 + m).clamp(0.0, 1.0),
    )
}

/// 24-hue (15 deg) center-weighted HSL clustering extracted from premultiplied BGRA pixels.
/// Avoids muddy hue averaging, ignores washed-out borders, and synthesizes a harmonious secondary
/// accent when artwork is monochromatic.
pub fn extract_dual_palette_from_bgra(bgra: &[u8], width: u32, height: u32) -> (Rgb, Rgb) {
    let needed_bytes = (width as usize)
        .checked_mul(height as usize)
        .and_then(|px| px.checked_mul(4));
    if width == 0 || height == 0 || needed_bytes.is_none_or(|n| bgra.len() < n) {
        return (DEFAULT_ACCENT1, DEFAULT_ACCENT2);
    }

    const BUCKETS: usize = 24;

    #[derive(Clone, Copy, Default)]
    struct Bucket {
        r: f32,
        g: f32,
        b: f32,
        w: f32,
    }

    let mut buckets = [Bucket::default(); BUCKETS];
    let mut fallback_r = 0.0f32;
    let mut fallback_g = 0.0f32;
    let mut fallback_b = 0.0f32;
    let mut fallback_n = 0.0f32;

    let step_x = (width / 36).max(1);
    let step_y = (height / 36).max(1);
    let half_w = (width as f32 * 0.5).max(1.0);
    let half_h = (height as f32 * 0.5).max(1.0);

    let mut y = 0u32;
    while y < height {
        let ny = ((y as f32 - half_h) / half_h).abs();
        let mut x = 0u32;
        while x < width {
            let idx = ((y as usize) * (width as usize) + (x as usize)) * 4;
            let a = bgra[idx + 3] as f32 / 255.0;
            if a > 0.2 {
                let b = (bgra[idx] as f32 / a).clamp(0.0, 255.0);
                let g = (bgra[idx + 1] as f32 / a).clamp(0.0, 255.0);
                let r = (bgra[idx + 2] as f32 / a).clamp(0.0, 255.0);

                fallback_r += r;
                fallback_g += g;
                fallback_b += b;
                fallback_n += 1.0;

                let (h, s, l) = rgb_to_hsl(r / 255.0, g / 255.0, b / 255.0);

                // Ignore near-grey, near-black, and near-white album margins
                if s >= 0.16 && (0.10..=0.90).contains(&l) {
                    let nx = ((x as f32 - half_w) / half_w).abs();
                    let center_w = 1.28 - 0.36 * (nx * nx + ny * ny).sqrt().min(1.0);
                    let lum_w = (1.0 - (l - 0.50).abs() * 1.25).max(0.10);
                    let weight = s.powf(1.65) * lum_w * center_w;
                    let bi = ((h / 15.0).floor() as usize).min(BUCKETS - 1);
                    buckets[bi].r += r * weight;
                    buckets[bi].g += g * weight;
                    buckets[bi].b += b * weight;
                    buckets[bi].w += weight;
                }
            }
            x += step_x;
        }
        y += step_y;
    }

    let normalize_color = |r: f32, g: f32, b: f32| -> Rgb {
        let (h, s, l) = rgb_to_hsl(r / 255.0, g / 255.0, b / 255.0);
        if s < 0.08 {
            let nl = l.clamp(0.55, 0.78);
            return Rgb { r: nl, g: nl, b: nl };
        }
        let ns = (s * 1.18 + 0.08).clamp(0.50, 0.94);
        let nl = l.clamp(0.46, 0.68);
        let (nr, ng, nb) = hsl_to_rgb(h, ns, nl);
        Rgb { r: nr, g: ng, b: nb }
    };

    let mut ranked: Vec<(usize, Bucket)> = buckets
        .iter()
        .copied()
        .enumerate()
        .filter(|(_, bk)| bk.w > 0.06)
        .collect();
    ranked.sort_by(|a, b| b.1.w.partial_cmp(&a.1.w).unwrap_or(std::cmp::Ordering::Equal));

    if let Some(&(idx1, b1)) = ranked.first() {
        let c1 = normalize_color(b1.r / b1.w, b1.g / b1.w, b1.b / b1.w);
        // Prefer a distinct secondary accent at least 45 degrees away (3 buckets) with real presence
        let min_w2 = b1.w * 0.14;
        let b2_opt = ranked
            .iter()
            .find(|(idx, bk)| {
                let d = idx.abs_diff(idx1);
                d.min(BUCKETS - d) >= 3 && bk.w >= min_w2
            })
            .or_else(|| {
                ranked.iter().find(|(idx, _)| {
                    let d = idx.abs_diff(idx1);
                    d.min(BUCKETS - d) >= 2
                })
            })
            .map(|(_, b)| *b);

        let c2 = if let Some(b2) = b2_opt {
            normalize_color(b2.r / b2.w, b2.g / b2.w, b2.b / b2.w)
        } else {
            // Monochromatic cover: synthesize a pleasant +38 deg analogous companion accent
            let (h, s, l) = rgb_to_hsl(c1.r, c1.g, c1.b);
            let (r, g, b) = hsl_to_rgb((h + 38.0) % 360.0, (s * 0.92).clamp(0.45, 0.90), (l + 0.05).clamp(0.45, 0.72));
            Rgb { r, g, b }
        };
        (c1, c2)
    } else if fallback_n > 0.0 {
        let c = normalize_color(
            fallback_r / fallback_n,
            fallback_g / fallback_n,
            fallback_b / fallback_n,
        );
        let (h, s, l) = rgb_to_hsl(c.r, c.g, c.b);
        let (r, g, b) = hsl_to_rgb((h + 35.0) % 360.0, s.max(0.30), l.clamp(0.50, 0.72));
        (c, Rgb { r, g, b })
    } else {
        (DEFAULT_ACCENT1, DEFAULT_ACCENT2)
    }
}
