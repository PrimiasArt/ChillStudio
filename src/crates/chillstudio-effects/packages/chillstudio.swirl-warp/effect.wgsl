struct Params { twist: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let d = uv - vec2<f32>(0.5);
    let falloff = max(0.0, 1.0 - length(d) * 1.8);
    let a = falloff * falloff * params.twist * 0.01745329;
    let rot = vec2<f32>(d.x * cos(a) - d.y * sin(a), d.x * sin(a) + d.y * cos(a));
    return sample(vec2<f32>(0.5) + rot);
}
