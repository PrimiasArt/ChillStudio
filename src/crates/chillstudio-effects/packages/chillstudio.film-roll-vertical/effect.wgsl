struct Params { gate: f32 }

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = smoothstep(0.0, 1.0, progress);
    let bar = params.gate * 0.005;
    let seam = 1.0 - p;
    let a = from_at(fract(uv + vec2<f32>(0.0, p)));
    let b = to_at(fract(uv + vec2<f32>(0.0, p)));
    let base = mix(a, b, step(seam, uv.y));
    let shade = smoothstep(0.0, bar, abs(uv.y - seam));
    return vec4<f32>(base.rgb * shade, base.a);
}
