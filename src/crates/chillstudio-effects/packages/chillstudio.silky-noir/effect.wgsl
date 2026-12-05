struct Params { amount: f32, contrast: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let amt = params.amount / 100.0;
    let con = params.contrast / 100.0;
    var out = mix(c.rgb, mono(c.rgb, vec3<f32>(0.3200, 0.5800, 0.1000)), amt);
    out = split_tone(out, vec3<f32>(0.0000, 0.0000, 0.0000), vec3<f32>(0.0400, 0.0400, 0.0400), amt);
    out = tint_midtones(out, vec3<f32>(-0.0200, -0.0200, -0.0200), amt);
    out = matte(out, 0.0000 * amt, mix(1.0, 1.0000, amt));
    out = film_curve(out, 0.5500 * con, 0.2600 * con);
    return vec4<f32>(out, c.a);
}
