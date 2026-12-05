struct Params { horizon: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let mid = params.horizon * 0.01;
    let my = mid - abs(uv.y - mid);
    return sample(vec2<f32>(uv.x, clamp(my, 0.0, 1.0)));
}
