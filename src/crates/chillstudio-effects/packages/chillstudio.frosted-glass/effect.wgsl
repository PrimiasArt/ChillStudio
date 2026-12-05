struct Params { frost: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let cell = floor(uv * frame.size);
    let jx = fract(cell.x * 0.37 + cell.y * 0.61) - 0.5;
    let jy = fract(cell.x * 0.73 + cell.y * 0.29) - 0.5;
    let spread = texel() * (params.frost * 0.18);
    return sample(uv + vec2<f32>(jx, jy) * spread);
}
