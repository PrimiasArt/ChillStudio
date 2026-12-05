struct Params { pitch: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let cells = max(vec2<f32>(2.0), frame.size / max(2.0, params.pitch));
    let cell_uv = (floor(uv * cells) + vec2<f32>(0.5)) / cells;
    let local = fract(uv * cells) - vec2<f32>(0.5);
    let dot_mask = 1.0 - smoothstep(0.34, 0.48, length(local));
    let c = sample(cell_uv);
    return vec4<f32>(c.rgb * (0.25 + 0.75 * dot_mask), c.a);
}
