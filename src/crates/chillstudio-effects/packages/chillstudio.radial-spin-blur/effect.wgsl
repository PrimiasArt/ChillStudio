struct Params { angle: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let d = uv - vec2<f32>(0.5);
    let step_rad = params.angle * 0.01745329 * 0.25;
    var acc = vec4<f32>(0.0);
    for (var i: i32 = -2; i <= 2; i++) {
        let a = f32(i) * step_rad;
        let rot = vec2<f32>(d.x * cos(a) - d.y * sin(a), d.x * sin(a) + d.y * cos(a));
        acc += sample(vec2<f32>(0.5) + rot);
    }
    return acc / 5.0;
}
