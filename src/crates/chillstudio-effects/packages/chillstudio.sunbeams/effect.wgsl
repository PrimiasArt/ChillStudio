struct Params { rays: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let ang = atan2(uv.y + 0.2, uv.x + 0.2);
    let beam = (0.5 + 0.5 * sin(ang * 14.0 + frame.time * 0.8)) * max(0.0, 1.2 - (uv.x + uv.y) * 0.55);
    let glow = vec3<f32>(1.0, 0.78, 0.42) * beam * (params.rays * 0.004);
    return vec4<f32>(c.rgb + glow, c.a);
}
