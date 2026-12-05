struct Params { soft: f32 }

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let scale = max(0.05, progress * 2.4);
    let p = vec2<f32>((uv.x - 0.5) / scale, (0.58 - uv.y) / scale);
    let a = p.x * p.x + p.y * p.y - 0.18;
    let sdf = a * a * a - p.x * p.x * p.y * p.y * p.y;
    let s = params.soft * 0.003;
    let m = smoothstep(-s, s, sdf);
    return mix(to_at(uv), from_at(uv), m);
}
