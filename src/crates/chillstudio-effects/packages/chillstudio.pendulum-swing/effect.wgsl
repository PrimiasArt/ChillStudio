struct Params { arc: f32 }

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = smoothstep(0.0, 1.0, progress);
    let pivot = vec2<f32>(0.5, -0.2);
    let ang = p * params.arc * 0.01745329;
    let d = uv - pivot;
    let swung = pivot + vec2<f32>(d.x * cos(ang) - d.y * sin(ang), d.x * sin(ang) + d.y * cos(ang));
    let a = from_at(swung);
    let b = to_at(uv);
    return mix(a, b, p);
}
