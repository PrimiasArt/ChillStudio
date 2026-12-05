struct Params { depth: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let d = abs(uv - vec2<f32>(0.5)) * 2.0;
    let box_d = max(d.x, d.y);
    let ring = step(box_d, params.depth * 0.01);
    let inner_uv = vec2<f32>(0.5) + (uv - vec2<f32>(0.5)) / max(0.1, params.depth * 0.01);
    return mix(sample(uv), sample(clamp(inner_uv, vec2<f32>(0.0), vec2<f32>(1.0))), ring);
}
