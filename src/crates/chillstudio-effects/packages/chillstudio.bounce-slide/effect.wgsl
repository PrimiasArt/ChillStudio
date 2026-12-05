struct Params { bounce: f32 }

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let amp = params.bounce * 0.0022;
    let p = clamp(progress + sin(progress * 6.2831853) * amp * (1.0 - progress), 0.0, 1.0);
    let a = from_at(uv + vec2<f32>(p, 0.0));
    let b = to_at(uv - vec2<f32>(1.0 - p, 0.0));
    return mix(a, b, smoothstep(1.0 - p - 0.02, 1.0 - p + 0.02, uv.x));
}
