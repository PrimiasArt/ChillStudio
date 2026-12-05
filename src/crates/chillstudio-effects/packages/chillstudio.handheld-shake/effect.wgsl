struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let k = params.amount * 0.0006;
    let dx = sin(frame.time * 3.7) * k + cos(frame.time * 7.1) * k * 0.5;
    let dy = cos(frame.time * 4.3) * k + sin(frame.time * 6.3) * k * 0.5;
    let zoom = 1.0 - params.amount * 0.0012;
    let p = vec2<f32>(0.5) + (uv - vec2<f32>(0.5)) * zoom + vec2<f32>(dx, dy);
    return sample(p);
}
