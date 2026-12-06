struct Params {
    amount: f32,
    shape: f32,
    size: f32,
    feather: f32,
    cx: f32,
    cy: f32,
    angle: f32,
    roundness: f32,
    invert: f32,
}

fn sd_heart_unit(q_in: vec2<f32>) -> f32 {
    var q = vec2<f32>(abs(q_in.x), -q_in.y + 0.32);
    if (q.y + q.x > 1.0) {
        return sqrt(dot(q - vec2<f32>(0.25, 0.75), q - vec2<f32>(0.25, 0.75))) - 0.35355338;
    }
    let d1 = dot(q - vec2<f32>(0.0, 1.0), q - vec2<f32>(0.0, 1.0));
    let m = 0.5 * max(q.x + q.y, 0.0);
    let d2 = dot(q - vec2<f32>(m, m), q - vec2<f32>(m, m));
    let s = sign(q.x - q.y);
    return sqrt(min(d1, d2)) * s;
}

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let mix_k = clamp(params.amount * 0.01, 0.0, 1.0);
    if (mix_k <= 0.001) {
        return c;
    }

    let aspect = frame.size.x / max(frame.size.y, 1.0);
    let center = vec2<f32>(0.5 + params.cx * 0.01, 0.5 + params.cy * 0.01);
    let rel = uv - center;
    let p0 = vec2<f32>(rel.x * aspect, rel.y);

    let rad_ang = -params.angle * 0.017453292;
    let ca = cos(rad_ang);
    let sa = sin(rad_ang);
    let p = vec2<f32>(p0.x * ca - p0.y * sa, p0.x * sa + p0.y * ca);

    let rad_s = max(params.size * 0.005, 0.01);
    var sd: f32 = 0.0;

    if (params.shape < 0.5) {
        // 0: Linear Split
        sd = p.y;
    } else if (params.shape < 1.5) {
        // 1: Mirror Band
        sd = abs(p.y) - rad_s * 0.65;
    } else if (params.shape < 2.5) {
        // 2: Circle
        sd = length(p) - rad_s;
    } else if (params.shape < 3.5) {
        // 3: Rounded Rectangle
        let b = vec2<f32>(rad_s * 1.25, rad_s * 0.85);
        let cr = clamp(params.roundness * 0.01, 0.0, 0.99) * min(b.x, b.y);
        let d = abs(p) - (b - vec2<f32>(cr));
        sd = length(max(d, vec2<f32>(0.0))) + min(max(d.x, d.y), 0.0) - cr;
    } else if (params.shape < 4.5) {
        // 4: Heart
        let scale_h = max(rad_s * 1.45, 0.02);
        sd = sd_heart_unit(p / scale_h) * scale_h;
    } else {
        // 5: 5-Point Star
        let ang = atan2(p.x, -p.y);
        let sector = 1.25663706;
        let half_s = 0.62831853;
        let shifted = ang + half_s;
        let wrapped = shifted - sector * floor(shifted / sector);
        let local_a = abs(wrapped - half_s);
        let r_star = rad_s * (1.0 - 0.52 * (local_a / half_s));
        sd = length(p) - r_star;
    }

    let f_w = max(params.feather * 0.004, 0.0015);
    let inside_a = 1.0 - smoothstep(-f_w, f_w, sd);
    let mask_a = select(inside_a, 1.0 - inside_a, params.invert > 0.5);
    let out_a = c.a * mix(1.0, mask_a, mix_k);
    return vec4<f32>(c.rgb, out_a);
}
