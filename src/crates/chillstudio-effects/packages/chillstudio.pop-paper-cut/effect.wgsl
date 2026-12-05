struct Params { paper: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let k = params.paper * 0.01;
    let cell = floor(uv * frame.size);
    let fibre = (fract(cell.x * 0.37 + cell.y * 0.61) - 0.5) * 0.08 * k;
    let warm = mix(c.rgb, c.rgb * vec3<f32>(1.04, 1.01, 0.94) + vec3<f32>(0.02 * k), k);
    return vec4<f32>(max(warm + vec3<f32>(fibre), vec3<f32>(0.0)), c.a);
}
