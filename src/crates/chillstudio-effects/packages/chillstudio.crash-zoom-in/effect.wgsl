struct Params { punch: f32 }

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = smoothstep(0.0, 1.0, progress);
    let burst = sin(progress * 3.14159265) * (params.punch * 0.006);
    let c = vec2<f32>(0.5, 0.5);
    var acc = vec4<f32>(0.0);
    for (var i: i32 = 0; i < 5; i++) {
        let k = 1.0 - f32(i) * burst * 0.12;
        let a = from_at(c + (uv - c) * max(0.15, k * (1.0 - p * 0.45)));
        let b = to_at(c + (uv - c) * (1.0 + (1.0 - p) * 0.65) * k);
        acc += mix(a, b, p);
    }
    let col = acc / 5.0;
    return vec4<f32>(col.rgb * (1.0 + burst * 0.25), col.a);
}
