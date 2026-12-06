struct Params {
    amount: f32,
    softness: f32,
    tone: f32,
    whiten: f32,
    clarity: f32,
}

fn skin_confidence(rgb: vec3<f32>) -> f32 {
    let s = sqrt(max(rgb, vec3<f32>(0.0)));
    let sum_c = s.r + s.g + s.b + 0.0001;
    let r_norm = s.r / sum_c;
    let g_norm = s.g / sum_c;
    let warm_gate = smoothstep(0.35, 0.44, r_norm) * smoothstep(0.24, 0.31, g_norm);
    let rg_order = smoothstep(0.01, 0.09, s.r - s.g) * smoothstep(0.01, 0.09, s.g - s.b * 0.85);
    let mid_luma = smoothstep(0.05, 0.16, luma(rgb)) * (1.0 - smoothstep(0.88, 0.99, luma(rgb)));
    return clamp(warm_gate * rg_order * mid_luma, 0.0, 1.0);
}

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let base = sample(uv);
    let strength = params.amount * 0.01;
    if strength <= 0.0001 || base.a <= 0.0001 {
        return base;
    }

    let step_px = texel() * (1.2 + params.softness * 0.035);
    let c0 = base.rgb;
    let lum0 = luma(c0);

    // 8-tap bilateral neighbourhood preserving sharp edges (eyes, brows, lips).
    let offsets = array<vec2<f32>, 8>(
        vec2<f32>( 1.0,  0.0),
        vec2<f32>(-1.0,  0.0),
        vec2<f32>( 0.0,  1.0),
        vec2<f32>( 0.0, -1.0),
        vec2<f32>( 1.4,  1.4),
        vec2<f32>(-1.4,  1.4),
        vec2<f32>( 1.4, -1.4),
        vec2<f32>(-1.4, -1.4),
    );

    var acc = c0;
    var w_sum = 1.0;
    var lap = vec3<f32>(0.0);
    for (var i = 0; i < 8; i = i + 1) {
        let nb = sample(uv + offsets[i] * step_px).rgb;
        let dl = luma(nb) - lum0;
        let w = exp(-(dl * dl) / 0.0085);
        acc = acc + nb * w;
        w_sum = w_sum + w;
        lap = lap + (c0 - nb);
    }
    let low_freq = acc / w_sum;
    let high_freq = lap * 0.125;

    let skin_w = skin_confidence(c0);
    let smooth_k = (params.softness * 0.01) * skin_w * 0.85;
    var col = mix(c0, low_freq, smooth_k);

    // Micro-clarity on non-skin features (eyelashes, iris, hair, wardrobe).
    let detail_k = (params.clarity * 0.01) * (1.0 - skin_w * 0.85) * 0.55;
    col = max(col + high_freq * detail_k, vec3<f32>(0.0));

    // Healthy rosy skin tone balance.
    let rosy = params.tone * 0.0024 * skin_w;
    col = max(col + vec3<f32>(rosy * 1.15, rosy * 0.25, rosy * 0.45), vec3<f32>(0.0));

    // Subtle teeth & sclera brightening on bright low-saturation highlights.
    let max_ch = max(col.r, max(col.g, col.b));
    let min_ch = min(col.r, min(col.g, col.b));
    let sat = (max_ch - min_ch) / max(max_ch, 0.001);
    let neutral_bright = smoothstep(0.32, 0.68, luma(col)) * (1.0 - smoothstep(0.14, 0.38, sat));
    let white_k = (params.whiten * 0.01) * neutral_bright * 0.22;
    col = col + vec3<f32>(white_k * 0.85, white_k * 0.95, white_k * 1.18);

    return vec4<f32>(mix(c0, col, strength), base.a);
}
