struct Params { split: f32 }

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = smoothstep(0.0, 1.0, progress);
    let amt = sin(progress * 3.14159265) * (params.split * 0.0025);
    let c = vec2<f32>(0.5, 0.5);
    let d = uv - c;
    let ar = from_at(c + d * (1.0 - amt)).r;
    let ag = from_at(uv).g;
    let ab = from_at(c + d * (1.0 + amt)).b;
    let br = to_at(c + d * (1.0 + amt)).r;
    let bg = to_at(uv).g;
    let bb = to_at(c + d * (1.0 - amt)).b;
    return vec4<f32>(mix(ar, br, p), mix(ag, bg, p), mix(ab, bb, p), 1.0);
}
