struct Params { warmth: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let grad = (1.0 - uv.y * 0.65) * (0.5 + 0.5 * uv.x);
    let sun = vec3<f32>(1.0, 0.58, 0.20) * grad * (params.warmth * 0.0045);
    return vec4<f32>(c.rgb + sun, c.a);
}
