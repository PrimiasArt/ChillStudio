struct Params { pull: f32 }

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = smoothstep(0.0, 1.0, progress);
    let env = sin(progress * 3.14159265) * (params.pull * 0.01);
    let c = vec2<f32>(0.5, 0.5);
    let d = uv - c;
    let factor = max(0.15, 1.0 - env * (0.65 - length(d)));
    let dark = 1.0 - env * 0.22;
    let base = mix(from_at(c + d / factor), to_at(c + d * factor), p);
    return vec4<f32>(base.rgb * dark, base.a);
}
