struct Params { prism: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let d = uv - vec2<f32>(0.5);
    let r2 = dot(d, d);
    let off = d * r2 * (params.prism * 0.0025);
    let r = sample(uv + off).r;
    let g = sample(uv).g;
    let b = sample(uv - off).b;
    let flare = vec3<f32>(0.9, 0.5, 1.0) * r2 * (params.prism * 0.002);
    return vec4<f32>(vec3<f32>(r, g, b) + flare, sample(uv).a);
}
