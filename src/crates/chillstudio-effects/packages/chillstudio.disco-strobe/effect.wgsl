struct Params { energy: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let t = frame.time * 4.0;
    let tint = vec3<f32>(0.5 + 0.5 * sin(t), 0.5 + 0.5 * sin(t + 2.094), 0.5 + 0.5 * sin(t + 4.188));
    let k = params.energy * 0.005;
    return vec4<f32>(c.rgb + tint * k, c.a);
}
