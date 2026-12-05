struct Params { leak: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let wave = 0.5 + 0.5 * sin(frame.time * 1.4 + uv.y * 3.0);
    let edge = max(0.0, 1.0 - uv.x * 1.45) * (0.6 + 0.4 * wave);
    let leak_col = vec3<f32>(1.0, 0.36, 0.08) * edge * (params.leak * 0.008);
    return vec4<f32>(c.rgb + leak_col, c.a);
}
