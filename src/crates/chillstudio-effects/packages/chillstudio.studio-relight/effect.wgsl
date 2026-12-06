struct Params {
    amount: f32,
    lx: f32,
    ly: f32,
    hue: f32,
    saturation: f32,
    ambient: f32,
    rim: f32,
}

fn hue_tint(deg: f32, sat: f32) -> vec3<f32> {
    let rad = deg * 0.0174532925;
    let wave = vec3<f32>(
        0.5 + 0.5 * cos(rad),
        0.5 + 0.5 * cos(rad - 2.0943951),
        0.5 + 0.5 * cos(rad - 4.1887902),
    );
    return mix(vec3<f32>(1.0), wave * 1.35, clamp(sat, 0.0, 1.0));
}

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let base = sample(uv);
    let strength = params.amount * 0.01;
    if strength <= 0.0001 || base.a <= 0.0001 {
        return base;
    }

    let span = texel() * 3.0;
    let l_left  = luma(sample(uv - vec2<f32>(span.x, 0.0)).rgb);
    let l_right = luma(sample(uv + vec2<f32>(span.x, 0.0)).rgb);
    let l_up    = luma(sample(uv - vec2<f32>(0.0, span.y)).rgb);
    let l_down  = luma(sample(uv + vec2<f32>(0.0, span.y)).rgb);

    let gx = (l_right - l_left) * 2.2;
    let gy = (l_down - l_up) * 2.2;
    let normal = normalize(vec3<f32>(-gx, -gy, 0.45));

    let light_uv = vec2<f32>(0.5 + params.lx * 0.006, 0.5 + params.ly * 0.006);
    let delta = light_uv - uv;
    let dist_sq = dot(delta, delta) + 0.28;
    let light_dir = normalize(vec3<f32>(delta.x, delta.y, 0.52));

    let ndotl = max(dot(normal, light_dir), 0.0);
    let atten = clamp(0.48 / dist_sq, 0.15, 1.65);
    let edge_mag = clamp(sqrt(gx * gx + gy * gy), 0.0, 1.5);
    let rim_term = edge_mag * (params.rim * 0.01) * (0.4 + 0.6 * ndotl);

    let tint = hue_tint(params.hue, params.saturation * 0.01);
    let amb = 1.0 - params.ambient * 0.01;
    let lit = base.rgb * (amb + tint * (ndotl * atten * 0.95 + rim_term * 0.85));

    return vec4<f32>(mix(base.rgb, max(lit, vec3<f32>(0.0)), strength), base.a);
}
