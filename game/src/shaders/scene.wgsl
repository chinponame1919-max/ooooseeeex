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
    misc2: vec4<f32>,  // x: fog_density
};

@group(0) @binding(0) var<uniform> g: Globals;

struct VertexInput {
    @location(0) pos: vec3<f32>,
    @location(1) nrm: vec3<f32>,
    @location(2) col: vec3<f32>,
    @location(3) seed: f32,
    @location(4) model0: vec4<f32>,
    @location(5) model1: vec4<f32>,
    @location(6) model2: vec4<f32>,
    @location(7) model3: vec4<f32>,
    @location(8) tint: vec4<f32>,
};

struct VertexOutput {
    @builtin(position) clip: vec4<f32>,
    @location(0) nrm: vec3<f32>,
    @location(1) col: vec3<f32>,
    @location(2) wpos: vec3<f32>,
    @location(3) seed: f32,
};

@vertex
fn vs_main(v: VertexInput) -> VertexOutput {
    let model = mat4x4<f32>(v.model0, v.model1, v.model2, v.model3);
    let wpos = model * vec4<f32>(v.pos, 1.0);
    var out: VertexOutput;
    out.clip = g.view_proj * wpos;
    out.nrm = normalize((model * vec4<f32>(v.nrm, 0.0)).xyz);
    out.col = v.col * v.tint.rgb;
    out.wpos = wpos.xyz;
    out.seed = v.seed;
    return out;
}

fn hash21(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453123);
}

@fragment
fn fs_main(v: VertexOutput) -> @location(0) vec4<f32> {
    var n = normalize(v.nrm);
    var color = v.col;

    let sd = normalize(g.sun_dir.xyz);
    let ndl = clamp(dot(n, sd) * 0.5 + 0.5, 0.0, 1.0);
    let ndl2 = ndl * ndl;
    var light = g.sun_color.rgb * ndl2 + g.ambient.rgb * (0.6 + 0.4 * n.y);
    color = color * light;

    let night = g.misc.z;
    if (v.seed > 0.001 && night > 0.02) {
        var uv = vec2<f32>(0.0, 0.0);
        var is_side = false;
        if (abs(n.x) > 0.7) {
            uv = vec2<f32>(v.wpos.z, v.wpos.y);
            is_side = true;
        } else if (abs(n.z) > 0.7) {
            uv = vec2<f32>(v.wpos.x, v.wpos.y);
            is_side = true;
        }
        if (is_side && uv.y > 2.0 && uv.y < 250.0) {
            let cell = floor(uv / vec2<f32>(3.2, 3.6));
            let fr = fract(uv / vec2<f32>(3.2, 3.6));
            let inwin = step(0.18, fr.x) * step(fr.x, 0.82) * step(0.30, fr.y) * step(fr.y, 0.85);
            let h = hash21(cell + vec2<f32>(v.seed * 91.7, v.seed * 57.3));
            let lit = step(0.45, h);
            color = color + vec3<f32>(1.0, 0.82, 0.45) * lit * inwin * night * 1.5;
        }
    }

    // Police siren glow on the ground-ish brighten for siren cars comes from tint pulsing.
    let dist = length(v.wpos - g.cam_pos.xyz);
    let fog = 1.0 - exp(-dist * dist * g.misc2.x);
    color = mix(color, g.fog_color.rgb, clamp(fog, 0.0, 1.0));

    return vec4<f32>(color, 1.0);
}
