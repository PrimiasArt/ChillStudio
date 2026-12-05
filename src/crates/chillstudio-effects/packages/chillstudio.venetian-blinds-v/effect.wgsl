struct Params { slats: f32 }

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let local = fract(uv.x * max(2.0, params.slats));
    let m = smoothstep(progress - 0.06, progress + 0.06, local);
    return mix(to_at(uv), from_at(uv), m);
}
