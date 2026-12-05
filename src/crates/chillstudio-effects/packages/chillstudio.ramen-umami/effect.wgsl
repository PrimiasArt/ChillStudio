struct Params { amount: f32, contrast: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let amt = params.amount / 100.0;
    let con = params.contrast / 100.0;
    let keep = 1.0 - skin_mask(c.rgb) * 0.5000;
    var out = white_balance(c.rgb, mix(6500.0, 5550.0, amt));
    out = vibrance(out, 0.2000 * amt);
    out = saturation(out, mix(1.0, 1.1800, amt));
    let sh_amt = amt * (1.0 - 0.5 * (1.0 - keep));
    out = split_tone(out, vec3<f32>(0.0200, -0.0100, -0.0300), vec3<f32>(0.1300, 0.0600, -0.0500), sh_amt);
    out = tint_midtones(out, vec3<f32>(0.0400, 0.0100, -0.0300), amt * keep);
    out = matte(out, 0.0100 * amt, mix(1.0, 0.9900, amt));
    out = film_curve(out, 0.3000 * con, 0.2800 * con);
    return vec4<f32>(out, c.a);
}
