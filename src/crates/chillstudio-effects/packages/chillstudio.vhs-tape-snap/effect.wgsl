struct Params { tear: f32 }

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = smoothstep(0.0, 1.0, progress);
    let env = sin(progress * 3.14159265) * (params.tear * 0.0012);
    let band = sin(uv.y * 42.0 + progress * 18.0) * env;
    let ar = from_at(uv + vec2<f32>(band + env, 0.0));
    let ag = from_at(uv + vec2<f32>(band, 0.0));
    let ab = from_at(uv + vec2<f32>(band - env, 0.0));
    let br = to_at(uv + vec2<f32>(band + env, 0.0));
    let bg = to_at(uv + vec2<f32>(band, 0.0));
    let bb = to_at(uv + vec2<f32>(band - env, 0.0));
    let out_a = vec4<f32>(ar.r, ag.g, ab.b, ag.a);
    let out_b = vec4<f32>(br.r, bg.g, bb.b, bg.a);
    return mix(out_a, out_b, p);
}
