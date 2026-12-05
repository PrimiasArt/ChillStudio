struct Params { density: f32 }

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = smoothstep(0.0, 1.0, progress);
    let wave = 0.5 + 0.5 * sin(uv.y * params.density * 3.14159265);
    let m = smoothstep(wave * 0.45, wave * 0.45 + 0.55, p);
    let glow = sin(progress * 3.14159265) * 0.08;
    let base = mix(from_at(uv), to_at(uv), m);
    return vec4<f32>(base.rgb + vec3<f32>(0.0, glow * 0.6, glow), base.a);
}
