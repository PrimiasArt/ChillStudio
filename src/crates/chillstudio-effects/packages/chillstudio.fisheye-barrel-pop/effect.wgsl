struct Params { bulge: f32 }

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = smoothstep(0.0, 1.0, progress);
    let k = sin(progress * 3.14159265) * (params.bulge * 0.012);
    let c = vec2<f32>(0.5, 0.5);
    let d = uv - c;
    let r2 = dot(d, d);
    let warped = c + d * (1.0 + k * r2);
    return mix(from_at(warped), to_at(warped), p);
}
