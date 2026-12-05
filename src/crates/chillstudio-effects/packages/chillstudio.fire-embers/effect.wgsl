struct Params { sparks: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let p = uv * 10.0 + vec2<f32>(sin(frame.time * 1.3) * 0.4, frame.time * 2.4);
    let cell = floor(p);
    let local = fract(p) - vec2<f32>(0.5);
    let center = vec2<f32>(fract(cell.x * 0.41 + cell.y * 0.53) - 0.5, fract(cell.x * 0.67 + cell.y * 0.31) - 0.5) * 0.5;
    let ember = (1.0 - smoothstep(0.05, 0.16, length(local - center))) * (params.sparks * 0.01);
    let warm_glow = vec3<f32>(1.0, 0.35, 0.05) * (uv.y * 0.12 * params.sparks * 0.01);
    return vec4<f32>(c.rgb + vec3<f32>(1.0, 0.45, 0.08) * ember + warm_glow, c.a);
}
