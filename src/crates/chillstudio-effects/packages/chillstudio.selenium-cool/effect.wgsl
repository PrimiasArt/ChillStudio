struct Params { amount: f32, contrast: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let amt = params.amount / 100.0;
    let con = params.contrast / 100.0;
    var out = mix(c.rgb, mono(c.rgb, vec3<f32>(0.2800, 0.6000, 0.1200)), amt);
    out = split_tone(out, vec3<f32>(-0.0200, 0.0000, 0.0400), vec3<f32>(0.0100, 0.0200, 0.0400), amt);
    out = tint_midtones(out, vec3<f32>(-0.0100, 0.0000, 0.0300), amt);
    out = matte(out, 0.0150 * amt, mix(1.0, 0.9900, amt));
    out = film_curve(out, 0.3400 * con, 0.2800 * con);
    return vec4<f32>(out, c.a);
}
