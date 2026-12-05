struct Params { amount: f32, contrast: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let amt = params.amount / 100.0;
    let con = params.contrast / 100.0;
    var out = mix(c.rgb, mono(c.rgb, vec3<f32>(0.3500, 0.5500, 0.1000)), amt);
    out = split_tone(out, vec3<f32>(0.0000, 0.0000, 0.0000), vec3<f32>(0.0000, 0.0000, 0.0000), amt);
    out = tint_midtones(out, vec3<f32>(0.0000, 0.0000, 0.0000), amt);
    out = matte(out, 0.0000 * amt, mix(1.0, 1.0000, amt));
    out = film_curve(out, 0.4800 * con, 0.3400 * con);
    return vec4<f32>(out, c.a);
}
