struct Params { stretch: f32 }

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = smoothstep(0.0, 1.0, progress);
    let env = sin(progress * 3.14159265) * (params.stretch * 0.008);
    let sx_a = 0.5 + (uv.x - 0.5) / (1.0 + env * 1.8);
    let sx_b = 0.5 + (uv.x - 0.5) * (1.0 + env * 1.4);
    return mix(from_at(vec2<f32>(sx_a, uv.y)), to_at(vec2<f32>(sx_b, uv.y)), p);
}
