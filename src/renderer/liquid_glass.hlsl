Texture2D backdropTex : register(t0);
SamplerState linSamp  : register(s0);

cbuffer GlassCB : register(b0) {
    float4 surf_and_dpi;   // (phys_w, phys_h, dpi_scale, time_s)
    float4 glass_dip;      // (gx, gy, gw, gh)
    float4 cap_rect_phys;  // (win_x - cap_x, win_y - cap_y, cap_w, cap_h)
    float4 params;         // (corner_r_dip, op_norm, is_light, blur_on)
    float4 mouse_and_fx;   // (mouse_dip_x, mouse_dip_y, glint_alpha, is_hdr)
    float4 tint_c1;        // (c1.r, c1.g, c1.b, tint_scale)
    float4 tint_c2;        // (c2.r, c2.g, c2.b, glass_level: -1=FrostedOnly, 0=Bajo, 1=Medio, 2=Alto)
    float4 audio_fx;       // (bass, beat, treble, reactive_intensity)
    float4 base_tint;      // (base_rgb.r, base_rgb.g, base_rgb.b, themed_body_t: <0=Aurora default)
};

struct VSOut {
    float4 pos : SV_POSITION;
    float2 uv  : TEXCOORD0;
};

VSOut vs_main(uint vid : SV_VertexID) {
    VSOut o;
    float2 p = float2((vid == 1) ? 3.0 : -1.0, (vid == 2) ? -3.0 : 1.0);
    o.pos = float4(p, 0.0, 1.0);
    o.uv  = float2(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);
    return o;
}

float sdRoundedBox(float2 p, float2 b, float r) {
    float2 q = abs(p) - b + r;
    return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - r;
}

float3 decodeBackdrop(float3 c, float is_hdr) {
    if (is_hdr > 0.5) {
        c = saturate(c / (1.0 + max(max(c.r, c.g), c.b) * 0.35));
        return pow(max(c, 1e-5), 1.0 / 2.2);
    }
    return saturate(c);
}

float3 sampleBlurred(float2 uv, float2 texel, float radius, float is_hdr) {
    static const float2 OFFSETS[8] = {
        float2( 1.000,  0.000),
        float2( 0.707,  0.707),
        float2( 0.000,  1.000),
        float2(-0.707,  0.707),
        float2(-1.000,  0.000),
        float2(-0.707, -0.707),
        float2( 0.000, -1.000),
        float2( 0.707, -0.707)
    };
    float2 pad = texel * 1.5;
    float3 acc = decodeBackdrop(backdropTex.Sample(linSamp, clamp(uv, pad, 1.0 - pad)).rgb, is_hdr) * 0.24;
    if (radius <= 0.35) {
        return acc / 0.24;
    }
    [unroll]
    for (int i = 0; i < 8; i++) {
        float2 s_uv = clamp(uv + OFFSETS[i] * texel * radius, pad, 1.0 - pad);
        acc += decodeBackdrop(backdropTex.Sample(linSamp, s_uv).rgb, is_hdr) * 0.095;
    }
    return acc;
}

float4 ps_main(VSOut i) : SV_TARGET {
    float phys_w    = surf_and_dpi.x;
    float phys_h    = surf_and_dpi.y;
    float dpi_scale = surf_and_dpi.z;
    float time_s    = surf_and_dpi.w;

    float2 px_phys = i.uv * float2(phys_w, phys_h);
    float2 px_dip  = px_phys / dpi_scale;

    float2 g_pos  = glass_dip.xy + float2(1.0, 1.0);
    float2 g_size = max(glass_dip.zw - float2(2.0, 2.0), float2(2.0, 2.0));
    float2 half_b = g_size * 0.5;
    float2 center = g_pos + half_b;
    float2 p      = px_dip - center;

    float corner_r = min(params.x, min(half_b.x, half_b.y));
    float op_norm  = params.y;
    float is_light = params.z;
    float blur_on  = params.w;
    float is_hdr   = mouse_and_fx.w;

    float d = sdRoundedBox(p, half_b, corner_r);
    float aa = 0.80 / dpi_scale;
    float mask = smoothstep(aa, -aa, d);
    if (mask <= 0.001) {
        return float4(0.0, 0.0, 0.0, 0.0);
    }

    // Smooth central-difference outward SDF normal (crease-free around rounded corners)
    float2 eps = float2(1.6, 0.0);
    float2 grad = float2(
        sdRoundedBox(p + eps.xy, half_b, corner_r) - sdRoundedBox(p - eps.xy, half_b, corner_r),
        sdRoundedBox(p + eps.yx, half_b, corner_r) - sdRoundedBox(p - eps.yx, half_b, corner_r)
    );
    float2 N = normalize(grad + float2(1e-5, 0.0));

    // Thick convex Apple iOS 26 Liquid Glass bevel profile
    float dist_in  = max(-d, 0.0);
    float bevel_w  = clamp(min(corner_r * 0.92, min(half_b.x, half_b.y) * 0.78), 10.0, 24.0);
    float u        = saturate(dist_in / bevel_w);
    float edge_rim = pow(1.0 - u, 2.25);

    // Glass FX intensity multiplier (-1=FrostedOnly, 0=Bajo, 1=Medio, 2=Alto)
    float fx_lvl        = tint_c2.w;
    float2 cap_size     = max(cap_rect_phys.zw, float2(1.0, 1.0));
    float2 texel        = 1.0 / cap_size;
    float2 base_uv      = (cap_rect_phys.xy + px_phys) * texel;

    if (fx_lvl < -0.5) {
        // Pure frosted backdrop for non-Aurora themes: crisp anti-aliased full rounded corners
        // with smooth multi-tap frosted blur and zero distortion/chroma override.
        float f_blur = lerp(3.8, 8.2, op_norm) * dpi_scale;
        float3 f_col = sampleBlurred(base_uv, texel, f_blur, is_hdr);
        return float4(saturate(f_col) * mask, mask);
    }

    float refr_scale    = (fx_lvl < 0.5) ? 0.48 : ((fx_lvl < 1.5) ? 1.00 : 1.65);
    float chroma_scale  = (fx_lvl < 0.5) ? 0.35 : ((fx_lvl < 1.5) ? 1.00 : 1.85);
    float fresnel_scale = (fx_lvl < 0.5) ? 0.65 : ((fx_lvl < 1.5) ? 1.00 : 1.40);
    float shimmer_scale = (fx_lvl < 0.5) ? 0.30 : ((fx_lvl < 1.5) ? 1.00 : 1.80);

    // Subtle convex dome magnification across interior + gentle organic shimmer at rim
    float2 norm_p  = p / max(half_b, float2(1.0, 1.0));
    float rx_bass  = pow(saturate(audio_fx.x), 1.20);
    float rx_beat  = pow(saturate(audio_fx.y), 1.15);
    float rx_treb  = pow(saturate(audio_fx.z), 1.20);
    float rx_int   = min(audio_fx.w, 1.12);
    float rx_wave  = sin(length(p) * 0.095 - time_s * 6.0) * (rx_bass * 0.72 + rx_beat * 1.75) * rx_int;
    float shimmer  = (sin(p.x * 0.085 + p.y * 0.065 + time_s * 1.05) * 0.42 * shimmer_scale + rx_wave) * edge_rim;
    float refr_dip = lerp(19.5, 11.5, op_norm) * refr_scale * (1.0 + min(rx_beat * 0.18 * rx_int, 0.22));

    // Snell's-law inward convex edge displacement + subtle interior lens dome
    float2 disp_dip = -N * (edge_rim * refr_dip + shimmer)
                      - norm_p * (1.85 * lerp(1.0, 0.55, op_norm) * refr_scale);
    float2 disp_phys = disp_dip * dpi_scale;
    float2 disp_uv   = disp_phys * texel;

    // Adaptive optical micro-blur (ultra-crisp crystal at low Cristal, lush frost when Blur ON)
    float blur_r = (blur_on > 0.5)
        ? lerp(3.4, 7.6, op_norm) * dpi_scale
        : lerp(0.75, 3.6, op_norm) * dpi_scale;

    // Prismatic RGB chromatic dispersion strongest along curved glass bevel
    float chroma = edge_rim * lerp(0.18, 0.10, op_norm) * chroma_scale * (1.0 + min(rx_beat * 0.36 * rx_int, 0.42));
    float2 uv_r  = base_uv + disp_uv * (1.0 - chroma);
    float2 uv_g  = base_uv + disp_uv;
    float2 uv_b  = base_uv + disp_uv * (1.0 + chroma);

    float3 col;
    if (chroma > 0.012) {
        float r_ch = sampleBlurred(uv_r, texel, blur_r, is_hdr).r;
        float g_ch = sampleBlurred(uv_g, texel, blur_r, is_hdr).g;
        float b_ch = sampleBlurred(uv_b, texel, blur_r, is_hdr).b;
        col = float3(r_ch, g_ch, b_ch);
    } else {
        col = sampleBlurred(uv_g, texel, blur_r, is_hdr);
    }

    // Subtle vibrancy boost characteristic of optical glass transmission
    float luma = dot(col, float3(0.299, 0.587, 0.114));
    col = saturate(lerp(float3(luma, luma, luma), col, 1.12));

    // Directional grazing Fresnel & inner caustic rim lighting
    float2 light_dir = normalize(float2(-0.62, -0.78));
    float ndl_top    = saturate(dot(-N, light_dir));
    float ndl_bot    = saturate(dot(N, light_dir));
    float fresnel    = pow(1.0 - u, 3.4);
    float caustic    = exp(-pow((u - 0.22) * 5.2, 2.0));

    // Interactive cursor proximity lens boost
    float2 m_delta   = (px_dip - mouse_and_fx.xy) / 96.0;
    float cursor_fx  = exp(-dot(m_delta, m_delta)) * mouse_and_fx.z;

    float3 c1 = tint_c1.rgb;
    float3 c2 = tint_c2.rgb;
    float ts  = tint_c1.a;
    float rx_caustic = min((rx_bass * 0.13 + rx_beat * 0.26 + rx_treb * 0.09) * rx_int, 0.38);

    if (base_tint.w >= 0.0) {
        // Themed Liquid Glass (all 24 non-Aurora themes + Custom Themes):
        // Preserve each theme's authentic base_rgb (including cover tint & editor overrides)
        // while softening body tint along the curved bevel so Snell refraction & RGB dispersion pop.
        float body_t = saturate(base_tint.w * (1.0 - edge_rim * 0.30));
        if (is_light > 0.5) {
            col = saturate(col * 1.04 + 0.03);
            col = lerp(col, base_tint.rgb, body_t);
            col += float3(1.0, 1.0, 1.0) * (fresnel * fresnel_scale * (0.28 + 0.24 * ndl_top + 0.20 * cursor_fx + rx_beat * 0.16 * rx_int));
            col += lerp(c1, c2, saturate(norm_p.x * 0.5 + 0.5)) * (caustic * (0.14 * ts * fresnel_scale + rx_caustic));
            col -= float3(0.07, 0.09, 0.14) * (fresnel * 0.12 * ndl_bot);
        } else {
            col *= lerp(0.88, 0.68, op_norm);
            col = lerp(col, base_tint.rgb, body_t);
            col += float3(0.95, 0.97, 1.0) * (fresnel * fresnel_scale * (0.18 + 0.22 * ndl_top + 0.12 * ndl_bot + 0.22 * cursor_fx + rx_beat * 0.20 * rx_int));
            col += lerp(c1, c2, saturate(norm_p.x * 0.5 + 0.5)) * (caustic * (0.15 * ts * fresnel_scale + rx_caustic));
        }
    } else if (is_light > 0.5) {
        // Claro: luminous optical quartz lift + cover-tinted base_rgb + white Fresnel refraction rim
        col = saturate(col * 1.05 + 0.045);
        float body_t = lerp(0.22, 0.72, op_norm);
        col = lerp(col, base_tint.rgb, body_t);
        col += float3(1.0, 1.0, 1.0) * (fresnel * fresnel_scale * (0.34 + 0.26 * ndl_top + 0.22 * cursor_fx + rx_beat * 0.18 * rx_int));
        col += lerp(c1, c2, saturate(norm_p.x * 0.5 + 0.5)) * (caustic * (0.14 * ts * fresnel_scale + rx_caustic));
        col -= float3(0.08, 0.11, 0.16) * (fresnel * 0.14 * ndl_bot);
    } else {
        // Oscuro: smoked obsidian crystal (tinted with cover base_rgb when Tinte != OFF) + meniscus & caustic
        col *= lerp(0.84, 0.62, op_norm);
        float body_t = lerp(0.14, 0.66, op_norm);
        col = lerp(col, base_tint.rgb, body_t);
        col += float3(0.94, 0.97, 1.0) * (fresnel * fresnel_scale * (0.20 + 0.24 * ndl_top + 0.14 * ndl_bot + 0.24 * cursor_fx + rx_beat * 0.22 * rx_int));
        col += lerp(c1, c2, saturate(norm_p.x * 0.5 + 0.5)) * (caustic * (0.16 * ts * fresnel_scale + rx_caustic));
    }

    col = saturate(col);
    return float4(col * mask, mask);
}
