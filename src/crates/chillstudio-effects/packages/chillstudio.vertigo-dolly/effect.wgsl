struct Params { zoom: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let amt = clamp(frame.clip_time * 0.12, 0.0, 1.0) * (params.zoom * 0.0035);
    return sample(vec2<f32>(0.5) + (uv - vec2<f32>(0.5)) * (1.0 - amt));
}
