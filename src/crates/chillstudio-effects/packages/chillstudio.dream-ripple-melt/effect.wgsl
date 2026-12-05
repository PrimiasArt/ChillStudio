struct Params { shimmer: f32 }

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = smoothstep(0.0, 1.0, progress);
    let amt = sin(progress * 3.14159265) * (params.shimmer * 0.0007);
    let wx = sin(uv.y * 28.0 + progress * 14.0) * amt;
    let wy = cos(uv.x * 24.0 + progress * 12.0) * amt;
    return mix(from_at(uv + vec2<f32>(wx, wy)), to_at(uv - vec2<f32>(wx, wy)), p);
}
