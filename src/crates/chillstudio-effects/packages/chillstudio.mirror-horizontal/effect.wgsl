struct Params { axis: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let mid = params.axis * 0.01;
    let mx = mid - abs(uv.x - mid);
    return sample(vec2<f32>(clamp(mx, 0.0, 1.0), uv.y));
}
