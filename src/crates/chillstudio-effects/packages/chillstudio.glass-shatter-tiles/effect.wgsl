struct Params { tiles: f32 }

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = smoothstep(0.0, 1.0, progress);
    let n = max(2.0, params.tiles);
    let local = fract(uv * n) - vec2<f32>(0.5);
    let refract_amt = sin(progress * 3.14159265) * 0.08;
    let spec = length(local) * sin(progress * 3.14159265) * 0.14;
    let base = mix(from_at(uv + local * refract_amt), to_at(uv - local * refract_amt), p);
    return vec4<f32>(base.rgb + vec3<f32>(spec), base.a);
}
