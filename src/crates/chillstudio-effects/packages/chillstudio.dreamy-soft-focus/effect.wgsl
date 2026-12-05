struct Params { mist: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let r = texel() * (2.0 + params.mist * 0.06);
    let avg = (sample(uv + vec2<f32>(r.x, 0.0)) + sample(uv - vec2<f32>(r.x, 0.0))
             + sample(uv + vec2<f32>(0.0, r.y)) + sample(uv - vec2<f32>(0.0, r.y))) * 0.25;
    let hi = smoothstep(0.25, 0.95, luma(avg.rgb));
    let k = params.mist * 0.006 * hi;
    return vec4<f32>(c.rgb + avg.rgb * k, c.a);
}
