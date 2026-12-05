struct Params { blocks: f32 }

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = smoothstep(0.0, 1.0, progress);
    let amt = sin(progress * 3.14159265);
    let cells = max(2.0, mix(240.0, max(4.0, 100.0 - params.blocks), amt));
    let q_uv = (floor(uv * cells) + vec2<f32>(0.5)) / cells;
    return mix(from_at(q_uv), to_at(q_uv), p);
}
