struct Params { twinkle: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let s = texel() * 3.0;
    let cross = (sample(uv + vec2<f32>(s.x, s.y)).rgb + sample(uv - vec2<f32>(s.x, s.y)).rgb
               + sample(uv + vec2<f32>(s.x, -s.y)).rgb + sample(uv - vec2<f32>(s.x, -s.y)).rgb) * 0.25;
    let hi = smoothstep(0.45, 1.0, luma(cross));
    let anim = 0.7 + 0.3 * cos(frame.time * 5.0);
    let boost = cross * hi * anim * (params.twinkle * 0.005);
    return vec4<f32>(c.rgb + boost, c.a);
}
