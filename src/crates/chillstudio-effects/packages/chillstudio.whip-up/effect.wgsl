struct Params { speed: f32 }

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = smoothstep(0.0, 1.0, progress);
    let blur = sin(progress * 3.14159265) * (params.speed * 0.0008);
    var acc = vec4<f32>(0.0);
    for (var i: i32 = -2; i <= 2; i++) {
        let dy = f32(i) * blur;
        let a = from_at(uv + vec2<f32>(0.0, p + dy));
        let b = to_at(uv - vec2<f32>(0.0, 1.0 - p - dy));
        acc += mix(a, b, step(1.0 - p, uv.y));
    }
    return acc / 5.0;
}
