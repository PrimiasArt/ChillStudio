struct Params { softness: f32 }

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let a = from_at(uv);
    let b = to_at(uv);
    let s = params.softness * 0.01;
    let lum = clamp(luma(a.rgb), 0.0, 1.0);
    let thresh = mix(-s, 1.0 + s, progress);
    let m = smoothstep(thresh - s, thresh + s, 1.0 - lum);
    return mix(b, a, m);
}
