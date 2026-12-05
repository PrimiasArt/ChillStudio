struct Params { columns: f32 }

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let col_idx = floor(uv.x * max(2.0, params.columns));
    let rnd = fract(col_idx * 0.37 + 0.23);
    let local_p = clamp(progress * 1.45 - rnd * 0.45, 0.0, 1.0);
    let a = from_at(uv + vec2<f32>(0.0, local_p));
    let b = to_at(uv - vec2<f32>(0.0, 1.0 - local_p));
    return mix(b, a, smoothstep(local_p - 0.04, local_p + 0.04, uv.y));
}
