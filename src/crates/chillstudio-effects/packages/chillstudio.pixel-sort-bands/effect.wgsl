struct Params { steps: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let n = max(2.0, params.steps);
    let q = floor(c.rgb * n + vec3<f32>(0.5)) / n;
    return vec4<f32>(mix(c.rgb, q, 0.75), c.a);
}
