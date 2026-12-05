struct Params { opacity: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let dx = min(uv.x, 1.0 - uv.x);
    let dy = min(uv.y, 1.0 - uv.y);
    let in_corner = step(dx, 0.16) * step(dy, 0.16);
    let on_line = (step(0.055, dx) * (1.0 - step(0.068, dx)) + step(0.055, dy) * (1.0 - step(0.068, dy)));
    let bracket = clamp(in_corner * on_line, 0.0, 1.0) * (params.opacity * 0.01);
    return vec4<f32>(mix(c.rgb, vec3<f32>(1.0), bracket), c.a);
}
