struct Params { mist: f32 }

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = smoothstep(0.0, 1.0, progress);
    let veil = sin(progress * 3.14159265) * (params.mist * 0.006);
    var acc = vec4<f32>(0.0);
    for (var i: i32 = -1; i <= 1; i++) {
        let off = vec2<f32>(f32(i) * veil * 0.04, f32(i) * veil * 0.03);
        acc += mix(from_at(uv + off), to_at(uv - off), p);
    }
    let base = acc / 3.0;
    return vec4<f32>(mix(base.rgb, vec3<f32>(0.92, 0.94, 1.0), veil * 0.65), base.a);
}
