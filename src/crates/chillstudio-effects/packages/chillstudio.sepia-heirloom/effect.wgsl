struct Params { amount: f32, contrast: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let amt = params.amount / 100.0;
    let con = params.contrast / 100.0;
    var out = mix(c.rgb, mono(c.rgb, vec3<f32>(0.3600, 0.5200, 0.1200)), amt);
    out = split_tone(out, vec3<f32>(0.0500, 0.0200, -0.0400), vec3<f32>(0.1400, 0.0800, -0.0600), amt);
    out = tint_midtones(out, vec3<f32>(0.0800, 0.0400, -0.0500), amt);
    out = matte(out, 0.0400 * amt, mix(1.0, 0.9600, amt));
    out = film_curve(out, 0.2200 * con, 0.3200 * con);
    return vec4<f32>(out, c.a);
}
