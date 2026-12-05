struct Params { gap: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let tiled = vec2<f32>(uv.x, fract(uv.y * 2.0));
    let c = sample(tiled);
    let seam = smoothstep(0.0, max(0.001, params.gap / frame.size.y), abs(uv.y - 0.5));
    return vec4<f32>(c.rgb * mix(1.0, seam, step(0.5, params.gap)), c.a);
}
