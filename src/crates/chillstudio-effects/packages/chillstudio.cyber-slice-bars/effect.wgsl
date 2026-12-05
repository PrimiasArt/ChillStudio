struct Params { bars: f32 }

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = smoothstep(0.0, 1.0, progress);
    let row = floor(uv.y * max(2.0, params.bars));
    let dir = select(-1.0, 1.0, fract(row * 0.5) < 0.5);
    let a = from_at(uv + vec2<f32>(dir * p, 0.0));
    let b = to_at(uv - vec2<f32>(dir * (1.0 - p), 0.0));
    let m = select(step(uv.x, p), step(1.0 - p, uv.x), dir > 0.0);
    return mix(a, b, m);
}
