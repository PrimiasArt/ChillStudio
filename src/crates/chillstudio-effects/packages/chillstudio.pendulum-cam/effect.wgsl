struct Params { angle: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let rad = sin(frame.time * 2.4) * params.angle * 0.01745329;
    let d = (uv - vec2<f32>(0.5)) * 0.86;
    let rot = vec2<f32>(d.x * cos(rad) - d.y * sin(rad), d.x * sin(rad) + d.y * cos(rad));
    return sample(vec2<f32>(0.5) + rot);
}
