struct Params { twist: f32 }

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = smoothstep(0.0, 1.0, progress);
    let rad = params.twist * 0.01745329;
    let c = vec2<f32>(0.5, 0.5);
    let d = uv - c;
    let ang_a = p * rad;
    let ang_b = -(1.0 - p) * rad;
    let rot_a = vec2<f32>(d.x * cos(ang_a) - d.y * sin(ang_a), d.x * sin(ang_a) + d.y * cos(ang_a));
    let rot_b = vec2<f32>(d.x * cos(ang_b) - d.y * sin(ang_b), d.x * sin(ang_b) + d.y * cos(ang_b));
    let a = from_at(c + rot_a * (1.0 + p * 0.8));
    let b = to_at(c + rot_b * (1.0 + (1.0 - p) * 0.8));
    return mix(a, b, p);
}
