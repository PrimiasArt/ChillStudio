struct Params { gain: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let d = uv - vec2<f32>(0.5);
    let vig = clamp(1.0 - dot(d, d) * 1.4, 0.0, 1.0);
    let lum = luma(c.rgb) * (0.6 + params.gain * 0.01);
    let nvg = vec3<f32>(lum * 0.14, lum * 1.15, lum * 0.28) * vig;
    return vec4<f32>(nvg, c.a);
}
