struct Params { feather: f32 }

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = smoothstep(0.0, 1.0, progress) * 0.5;
    let soft = max(0.002, params.feather * 0.003);
    let side_shift = select(p, -p, uv.y < 0.5);
    let a = from_at(uv + vec2<f32>(0.0, side_shift));
    let b = to_at(uv);
    let dist = abs(uv.y - 0.5);
    let open_mask = 1.0 - smoothstep(p - soft, p + soft, dist);
    return mix(a, b, open_mask);
}
