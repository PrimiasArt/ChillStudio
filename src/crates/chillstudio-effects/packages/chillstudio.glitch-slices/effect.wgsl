struct Params { chaos: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let band = floor(uv.y * 16.0);
    let tick = floor(frame.time * 12.0);
    let rnd = fract(band * 0.37 + tick * 0.61);
    let is_torn = step(1.0 - params.chaos * 0.006, rnd);
    let shift = (rnd - 0.5) * 0.16 * is_torn;
    let r = sample(uv + vec2<f32>(shift * 1.2, 0.0)).r;
    let g = sample(uv + vec2<f32>(shift, 0.0)).g;
    let b = sample(uv + vec2<f32>(shift * 0.8, 0.0)).b;
    return vec4<f32>(r, g, b, sample(uv).a);
}
