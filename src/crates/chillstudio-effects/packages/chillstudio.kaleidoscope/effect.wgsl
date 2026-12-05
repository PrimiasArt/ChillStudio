struct Params { segments: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let d = uv - vec2<f32>(0.5);
    let r = length(d);
    let seg = max(2.0, params.segments);
    let sector = 6.2831853 / seg;
    let a = atan2(d.y, d.x) + 3.14159265;
    let folded = abs(fract(a / sector) * sector - sector * 0.5);
    let p = vec2<f32>(0.5) + vec2<f32>(cos(folded), sin(folded)) * r;
    return sample(clamp(p, vec2<f32>(0.0), vec2<f32>(1.0)));
}
