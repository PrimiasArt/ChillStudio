struct Params { glow: f32 }

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = smoothstep(0.0, 1.0, progress);
    let flare = sin(progress * 3.14159265) * (params.glow * 0.01);
    let radial = 1.15 - distance(uv, vec2<f32>(0.5, 0.5));
    let tint = vec3<f32>(1.0, 0.62, 0.22) * flare * radial;
    let base = mix(from_at(uv), to_at(uv), p);
    return vec4<f32>(base.rgb + tint, base.a);
}
