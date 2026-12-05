struct Params { offset: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let shift = texel() * vec2<f32>(-params.offset * 0.7, -params.offset);
    let sh_a = sample(uv + shift).a * 0.55 * step(0.1, params.offset);
    let under = sh_a * (1.0 - c.a);
    let out_a = clamp(c.a + under, 0.0, 1.0);
    let out_rgb = (c.rgb * c.a) / max(out_a, 0.0001);
    return vec4<f32>(out_rgb, out_a);
}
