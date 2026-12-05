struct Params { grid: f32 }

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let g = max(2.0, params.grid);
    let cell = floor(uv * g);
    let parity = fract((cell.x + cell.y) * 0.5) * 0.35;
    let local = fract(uv.x * g) * 0.65 + parity;
    let p = progress * 1.35 - 0.15;
    let m = smoothstep(p - 0.08, p + 0.08, local);
    return mix(to_at(uv), from_at(uv), m);
}
