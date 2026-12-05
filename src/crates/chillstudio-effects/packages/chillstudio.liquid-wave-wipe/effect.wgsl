struct Params { wave: f32 }

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let amp = params.wave * 0.0025;
    let edge = mix(-0.2, 1.2, progress) + sin(uv.y * 12.56637) * amp;
    let warp = sin(progress * 3.14159265) * amp * 0.5;
    let a = from_at(uv + vec2<f32>(warp, 0.0));
    let b = to_at(uv - vec2<f32>(warp, 0.0));
    return mix(b, a, smoothstep(edge - 0.05, edge + 0.05, uv.x));
}
