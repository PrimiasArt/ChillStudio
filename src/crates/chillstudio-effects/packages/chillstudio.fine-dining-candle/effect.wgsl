struct Params { amount: f32, contrast: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let amt = params.amount / 100.0;
    let con = params.contrast / 100.0;
    let keep = 1.0 - skin_mask(c.rgb) * 0.6000;
    var out = white_balance(c.rgb, mix(6500.0, 5100.0, amt));
    out = vibrance(out, 0.1600 * amt);
    out = saturation(out, mix(1.0, 1.0800, amt));
    let sh_amt = amt * (1.0 - 0.5 * (1.0 - keep));
    out = split_tone(out, vec3<f32>(0.0100, -0.0200, -0.0300), vec3<f32>(0.1600, 0.0700, -0.0800), sh_amt);
    out = tint_midtones(out, vec3<f32>(0.0500, 0.0100, -0.0400), amt * keep);
    out = matte(out, 0.0000 * amt, mix(1.0, 0.9800, amt));
    out = film_curve(out, 0.3800 * con, 0.3200 * con);
    return vec4<f32>(out, c.a);
}
