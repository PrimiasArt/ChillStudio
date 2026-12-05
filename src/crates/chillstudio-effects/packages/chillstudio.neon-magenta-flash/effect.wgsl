struct Params { energy: f32 }

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = smoothstep(0.0, 1.0, progress);
    let pulse = sin(progress * 3.14159265) * (params.energy * 0.01);
    let neon = mix(vec3<f32>(1.0, 0.12, 0.75), vec3<f32>(0.10, 0.88, 1.0), uv.x) * pulse;
    let base = mix(from_at(uv), to_at(uv), p);
    return vec4<f32>(base.rgb + neon, base.a);
}
