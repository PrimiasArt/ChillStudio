struct Params { flash: f32 }

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = smoothstep(0.0, 1.0, progress);
    let burst = pow(sin(progress * 3.14159265), 2.2) * (params.flash * 0.012);
    let base = mix(from_at(uv), to_at(uv), p);
    return vec4<f32>(base.rgb + vec3<f32>(burst), base.a);
}
