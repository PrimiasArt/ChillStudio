struct Params { ripple: f32 }

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = smoothstep(0.0, 1.0, progress);
    let c = vec2<f32>(0.5, 0.5);
    let d = uv - c;
    let r = length(d) + 0.0001;
    let amp = sin(progress * 3.14159265) * (params.ripple * 0.0006);
    let wave = sin(r * 36.0 - progress * 16.0) * amp;
    let dir = d / r;
    return mix(from_at(uv + dir * wave), to_at(uv - dir * wave), p);
}
