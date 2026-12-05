struct Params { prism: f32 }

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let edge = mix(-0.15, 1.15, progress);
    let m = smoothstep(edge - 0.12, edge + 0.12, uv.x);
    let band = exp(-pow((uv.x - edge) * 9.0, 2.0)) * (params.prism * 0.01);
    let rainbow = vec3<f32>(0.95, 0.45, 1.0) * band;
    let base = mix(to_at(uv), from_at(uv), m);
    return vec4<f32>(base.rgb + rainbow, base.a);
}
