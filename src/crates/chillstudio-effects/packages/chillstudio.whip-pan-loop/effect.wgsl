struct Params { speed: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let pulse = pow(max(0.0, sin(frame.time * 3.14159265)), 8.0);
    let blur = pulse * params.speed * 0.0006;
    var acc = vec4<f32>(0.0);
    for (var i: i32 = -2; i <= 2; i++) {
        acc += sample(fract(uv + vec2<f32>(pulse * 0.25 + f32(i) * blur, 0.0)));
    }
    return acc / 5.0;
}
