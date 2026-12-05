struct Params { depth: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let wave = 0.5 + 0.5 * sin(uv.y * 20.0);
    let shade = 1.0 - wave * (params.depth * 0.005);
    return vec4<f32>(c.rgb * shade, c.a);
}
