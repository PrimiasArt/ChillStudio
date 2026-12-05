struct Params { shimmer: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let ribbon = 0.5 + 0.5 * sin(uv.x * 5.0 + sin(uv.y * 4.0 + frame.time));
    let col = mix(vec3<f32>(0.08, 0.90, 0.65), vec3<f32>(0.55, 0.25, 1.0), uv.y);
    let k = params.shimmer * 0.0035 * ribbon * (1.0 - uv.y * 0.5);
    return vec4<f32>(c.rgb + col * k, c.a);
}
