struct Globals {
    view_proj: mat4x4<f32>,
    cam_pos: vec4<f32>,
    cam_right: vec4<f32>,
    cam_up: vec4<f32>,
    cam_fwd: vec4<f32>,
    sun_dir: vec4<f32>,
    sun_color: vec4<f32>,
    ambient: vec4<f32>,
    zenith: vec4<f32>,
    horizon: vec4<f32>,
    misc: vec4<f32>,   // x: tan_half_fov, y: aspect, z: night, w: time
    fog_color: vec4<f32>,
    misc2: vec4<f32>,
};

@group(0) @binding(0) var<uniform> g: Globals;

struct SkyOutput {
    @builtin(position) clip: vec4<f32>,
    @location(0) ray_uv: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) vi: u32) -> SkyOutput {
    var p = vec2<f32>(-1.0, -1.0);
    if (vi == 1u) { p = vec2<f32>(3.0, -1.0); }
    else if (vi == 2u) { p = vec2<f32>(-1.0, 3.0); }
    var out: SkyOutput;
    out.clip = vec4<f32>(p, 1.0, 1.0);
    out.ray_uv = p;
    return out;
}

fn hash31(p: vec3<f32>) -> f32 {
    return fract(sin(dot(p, vec3<f32>(127.1, 311.7, 74.7))) * 43758.5453123);
}

@fragment
fn fs_main(v: SkyOutput) -> @location(0) vec4<f32> {
    let tan_h = g.misc.x;
    let aspect = g.misc.y;
    let dir = normalize(
        g.cam_fwd.xyz
        + g.cam_right.xyz * v.ray_uv.x * tan_h * aspect
        + g.cam_up.xyz * v.ray_uv.y * tan_h
    );

    let t = clamp(dir.y * 0.5 + 0.5, 0.0, 1.0);
    var color = mix(g.horizon.rgb, g.zenith.rgb, pow(t, 0.8));

    let s = max(dot(dir, normalize(g.sun_dir.xyz)), 0.0);
    color = color + g.sun_color.rgb * pow(s, 900.0) * 3.0;
    color = color + g.sun_color.rgb * pow(s, 6.0) * 0.18;

    let night = g.misc.z;
    if (night > 0.05 && dir.y > 0.02) {
        let h = hash31(floor(dir * 260.0));
        let star = step(0.9982, h);
        color = color + vec3<f32>(0.9, 0.93, 1.0) * star * night * (0.4 + 0.6 * dir.y);
    }

    return vec4<f32>(color, 1.0);
}
