struct Params { bars: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let h = params.bars * 0.01;
    let edge_dist = min(uv.y, 1.0 - uv.y);
    let mask = smoothstep(h - 0.004, h + 0.004, edge_dist);
    return vec4<f32>(c.rgb * mask, c.a);
}
