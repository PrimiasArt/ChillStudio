struct Params { chaos: f32 }

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = smoothstep(0.0, 1.0, progress);
    let env = sin(progress * 3.14159265) * (params.chaos * 0.01);
    let cell = floor(uv * 8.0);
    let n = fract(cell.x * 0.37 + cell.y * 0.61 + 0.19);
    let shift = vec2<f32>((n - 0.5) * env * 0.25, 0.0);
    let base = mix(from_at(uv + shift), to_at(uv - shift), smoothstep(n * 0.5 + 0.15, n * 0.5 + 0.35, p));
    let inv = mix(base.rgb, vec3<f32>(1.0) - base.rgb, env * 0.18);
    return vec4<f32>(inv, base.a);
}
