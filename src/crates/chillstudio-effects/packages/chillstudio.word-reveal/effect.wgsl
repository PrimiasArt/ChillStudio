struct Params { amount: f32, span: f32, words: f32, softness: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let mix_k = clamp(params.amount * 0.01, 0.0, 1.0);
    if (c.a <= 0.001 || mix_k <= 0.001) {
        return c;
    }
    let r_ord = reveal_order(uv);
    let w_count = max(round(params.words), 1.0);
    let dur = max(params.span, 0.1);
    let prog = clamp(frame.clip_time / dur, 0.0, 1.0);
    let feather = 0.02 + clamp(params.softness * 0.01, 0.0, 1.0) * (0.45 / max(w_count, 1.0));
    let vis = select(1.0, 1.0 - smoothstep(prog - feather * 0.5, prog + feather * 0.5, r_ord), r_ord > 0.002);
    let out_a = c.a * mix(1.0, vis, mix_k);
    return vec4<f32>(c.rgb, out_a);
}
