struct Params { mix_amt: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let lum = clamp(luma(c.rgb), 0.0, 1.0);
    let q = floor(lum * 3.99) / 3.0;
    let lcd = mix(vec3<f32>(0.04, 0.12, 0.04), vec3<f32>(0.60, 0.74, 0.16), q);
    return vec4<f32>(mix(c.rgb, lcd, params.mix_amt * 0.01), c.a);
}
