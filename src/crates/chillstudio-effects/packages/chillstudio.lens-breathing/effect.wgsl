struct Params { breathe: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let b = (0.5 + 0.5 * sin(frame.time * 1.6)) * (params.breathe * 0.0012);
    let d = uv - vec2<f32>(0.5);
    return sample(vec2<f32>(0.5) + d * (1.0 - b * (1.0 + dot(d, d))));
}
