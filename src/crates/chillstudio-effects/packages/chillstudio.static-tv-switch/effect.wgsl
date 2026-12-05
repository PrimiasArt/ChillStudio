struct Params { snap: f32 }

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let env = sin(progress * 3.14159265);
    let scale_y = max(0.08, 1.0 - env * (params.snap * 0.007));
    let sy = 0.5 + (uv.y - 0.5) / scale_y;
    let a = from_at(vec2<f32>(uv.x, clamp(sy, 0.0, 1.0)));
    let b = to_at(vec2<f32>(uv.x, clamp(sy, 0.0, 1.0)));
    let base = mix(a, b, smoothstep(0.42, 0.58, progress));
    let beam = exp(-abs(uv.y - 0.5) * 18.0) * env * (params.snap * 0.008);
    return vec4<f32>(base.rgb + vec3<f32>(beam), base.a);
}
