struct Params { zoom: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let local = fract(uv * 2.0);
    let z = 100.0 / max(50.0, params.zoom);
    return sample(vec2<f32>(0.5) + (local - vec2<f32>(0.5)) * z);
}
