struct Params { blur: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let dist = smoothstep(0.12, 0.45, abs(uv.y - 0.5));
    let r = texel() * dist * (params.blur * 0.12);
    var acc = vec4<f32>(0.0);
    for (var y: i32 = -1; y <= 1; y++) {
        for (var x: i32 = -1; x <= 1; x++) {
            acc += sample(uv + vec2<f32>(f32(x) * r.x, f32(y) * r.y));
        }
    }
    return acc / 9.0;
}
