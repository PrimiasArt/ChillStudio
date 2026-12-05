struct Params { pulse: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let ph = fract(frame.time * 1.2);
    let thump = exp(-pow((ph - 0.15) * 14.0, 2.0)) + 0.65 * exp(-pow((ph - 0.32) * 16.0, 2.0));
    let scale = 1.0 - thump * (params.pulse * 0.002);
    return sample(vec2<f32>(0.5) + (uv - vec2<f32>(0.5)) * scale);
}
