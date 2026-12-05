struct Params { shade: f32 }

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let diag = (uv.x + uv.y) * 0.5;
    let edge = mix(-0.1, 1.1, progress);
    let m = smoothstep(edge - 0.03, edge + 0.03, diag);
    let shadow = 1.0 - exp(-abs(diag - edge) * 18.0) * (params.shade * 0.004);
    let base = mix(to_at(uv), from_at(uv), m);
    return vec4<f32>(base.rgb * shadow, base.a);
}
