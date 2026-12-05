struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let k = params.amount * 0.01;
    let scan = 0.78 + 0.22 * sin(uv.y * 16.0 + frame.time * 12.0);
    let holo = vec3<f32>(0.12, 0.82, 1.0) * (luma(c.rgb) * 1.25 + 0.08) * scan;
    return vec4<f32>(mix(c.rgb, holo, k), c.a);
}
