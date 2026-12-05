struct Params { width: f32, shadow: f32, tone: f32 }

const DIST_SCALE: f32 = 64.0;

fn dilate_x(uv: vec2<f32>) -> vec4<f32> {
    let step_x = texel().x;
    var best = DIST_SCALE;
    for (var dx: i32 = -52; dx <= 52; dx++) {
        let u = uv.x + f32(dx) * step_x;
        if (u >= 0.0 && u <= 1.0) {
            let a = textureSampleLevel(source, source_sampler, vec2<f32>(u, uv.y), 0.0).a;
            if (a > 0.05) {
                let d = max(abs(f32(dx)) - (a - 0.5), 0.0);
                best = min(best, d);
            }
        }
    }
    return vec4<f32>(best / DIST_SCALE, 0.0, 0.0, 1.0);
}

fn dilate_y(uv: vec2<f32>) -> vec4<f32> {
    let step_y = dilate_x_texel().y;
    var best = DIST_SCALE;
    for (var dy: i32 = -52; dy <= 52; dy++) {
        let v = uv.y + f32(dy) * step_y;
        if (v >= 0.0 && v <= 1.0) {
            let dx = dilate_x_at(vec2<f32>(uv.x, v)).r * DIST_SCALE;
            if (dx < DIST_SCALE - 0.5) {
                let d = sqrt(dx * dx + f32(dy * dy));
                best = min(best, d);
            }
        }
    }
    return vec4<f32>(best / DIST_SCALE, 0.0, 0.0, 1.0);
}

fn border_colour(tone: f32) -> vec3<f32> {
    if (tone < 0.5) {
        return vec3<f32>(1.0, 1.0, 1.0);
    }
    if (tone < 1.5) {
        return from_display(vec3<f32>(1.0, 0.965, 0.89));
    }
    if (tone < 2.5) {
        return from_display(vec3<f32>(1.0, 0.84, 0.04));
    }
    return vec3<f32>(0.012, 0.012, 0.015);
}

fn over_premul(bottom: vec4<f32>, top_rgb: vec3<f32>, top_a: f32) -> vec4<f32> {
    let a = clamp(top_a, 0.0, 1.0);
    return vec4<f32>(top_rgb * a + bottom.rgb * (1.0 - a), a + bottom.a * (1.0 - a));
}

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let d = dilate_y_at(uv).r * DIST_SCALE;
    let sh_uv = uv - texel() * vec2<f32>(3.0 + params.width * 0.16, 4.0 + params.width * 0.22);
    let d_sh = dilate_y_at(clamp(sh_uv, vec2<f32>(0.0), vec2<f32>(1.0))).r * DIST_SCALE;
    let sh_inside = sh_uv.x >= 0.0 && sh_uv.y >= 0.0;

    let w = params.width;
    let border_a = select(0.0, 1.0 - smoothstep(max(w - 0.85, 0.0), w + 0.85, d), w > 0.05);
    let shadow_raw = (1.0 - smoothstep(w, w + 7.5, d_sh)) * (params.shadow * 0.0065);
    let shadow_a = select(0.0, shadow_raw, sh_inside);

    var comp = vec4<f32>(0.0, 0.0, 0.0, shadow_a);
    comp = over_premul(comp, border_colour(params.tone), border_a);
    comp = over_premul(comp, c.rgb, c.a);

    if (comp.a <= 1e-5) {
        return vec4<f32>(0.0, 0.0, 0.0, 0.0);
    }
    return vec4<f32>(comp.rgb / comp.a, comp.a);
}
