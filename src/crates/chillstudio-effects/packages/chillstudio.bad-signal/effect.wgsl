struct Params { hum: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let k = params.hum * 0.01;
    let wave = sin(uv.y * 14.0 + frame.time * 6.0) * 0.02 * k;
    let c = sample(uv + vec2<f32>(wave, 0.0));
    let bar = 1.0 + 0.15 * k * sin(uv.y * 6.2831853 - frame.time * 3.0);
    return vec4<f32>(c.rgb * bar, c.a);
}
