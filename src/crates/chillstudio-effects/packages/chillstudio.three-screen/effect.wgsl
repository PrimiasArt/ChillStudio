struct Params { dim: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let row = floor(uv.y * 3.0);
    let c = sample(vec2<f32>(uv.x, fract(uv.y * 3.0)));
    let outer = abs(row - 1.0);
    let shade = 1.0 - outer * (params.dim * 0.01);
    return vec4<f32>(c.rgb * shade, c.a);
}
