struct Params { tint: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let k = params.tint * 0.01;
    let lum = luma(c.rgb);
    let scan = 0.90 + 0.10 * sin(uv.y * 18.0);
    let cctv = vec3<f32>(lum * 0.65, lum * 1.08, lum * 0.85) * scan;
    return vec4<f32>(mix(c.rgb, cctv, k), c.a);
}
