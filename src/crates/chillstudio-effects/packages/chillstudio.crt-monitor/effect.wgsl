struct Params { curve: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let k = params.curve * 0.003;
    let d = uv - vec2<f32>(0.5);
    let warped = vec2<f32>(0.5) + d * (1.0 + dot(d, d) * k * 2.2);
    let c = sample(clamp(warped, vec2<f32>(0.0), vec2<f32>(1.0)));
    let scan = 1.0 - (0.5 + 0.5 * sin(warped.y * 18.0)) * 0.12;
    let vig = clamp(1.0 - dot(d, d) * (0.4 + params.curve * 0.01), 0.0, 1.0);
    return vec4<f32>(c.rgb * scan * vig, c.a);
}
