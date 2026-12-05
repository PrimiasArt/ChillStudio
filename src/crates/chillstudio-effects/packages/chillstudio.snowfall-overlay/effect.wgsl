struct Params { snow: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let p = uv * 12.0 + vec2<f32>(sin(frame.time * 0.7) * 0.5, -frame.time * 1.8);
    let cell = floor(p);
    let local = fract(p) - vec2<f32>(0.5);
    let center = vec2<f32>(fract(cell.x * 0.37 + cell.y * 0.61) - 0.5, fract(cell.x * 0.73 + cell.y * 0.29) - 0.5) * 0.5;
    let flake = (1.0 - smoothstep(0.06, 0.18, length(local - center))) * (params.snow * 0.008);
    return vec4<f32>(c.rgb + vec3<f32>(flake), c.a);
}
