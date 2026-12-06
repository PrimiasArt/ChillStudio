struct Params { amount: f32, span: f32, words: f32, tone: f32, dim: f32 }

fn karaoke_colour(tone: f32) -> vec3<f32> {
    if (tone < 0.5) {
        return vec3<f32>(1.0, 0.78, 0.0);
    }
    if (tone < 1.5) {
        return vec3<f32>(0.04, 0.85, 0.22);
    }
    if (tone < 2.5) {
        return vec3<f32>(0.0, 0.82, 1.0);
    }
    return vec3<f32>(1.0, 0.06, 0.36);
}

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let mix_k = clamp(params.amount * 0.01, 0.0, 1.0);
    if (c.a <= 0.005 || mix_k <= 0.001) {
        return c;
    }
    let r_ord = reveal_order(uv);
    let w_count = max(round(params.words), 1.0);
    let dur = max(params.span, 0.1);
    let prog = clamp(frame.clip_time / dur, 0.0, 0.9999);
    let cur_idx = floor(prog * w_count);
    let denom = max(w_count - 1.0, 1.0);
    let cur_r = select(0.0, cur_idx / denom, w_count > 1.5);
    let tol = select(1.0, 0.48 / denom, w_count > 1.5);

    let is_current = abs(r_ord - cur_r) <= tol;
    let is_upcoming = (w_count > 1.5) && (r_ord > cur_r + tol);

    let lum = luma(c.rgb);
    let glyph_mask = smoothstep(0.18, 0.45, lum);
    let tint = karaoke_colour(params.tone) * max(lum, 0.85);

    var styled = c.rgb;
    if (is_current) {
        styled = mix(c.rgb, tint, glyph_mask);
    } else if (is_upcoming) {
        let dim_f = 1.0 - clamp(params.dim * 0.01, 0.0, 0.75) * glyph_mask;
        styled = c.rgb * dim_f;
    }
    return vec4<f32>(mix(c.rgb, styled, mix_k), c.a);
}
