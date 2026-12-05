struct Params { soft: f32 }

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let d = abs(uv.x - 0.5) + abs(uv.y - 0.5);
    let s = params.soft * 0.005;
    let r = mix(-s, 1.05 + s, progress);
    let m = smoothstep(r - s, r + s, d);
    return mix(to_at(uv), from_at(uv), m);
}
