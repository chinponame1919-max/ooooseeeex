struct UiGlobals {
    screen: vec4<f32>, // x: 2/w, y: -2/h, z: -1, w: 1
};

@group(0) @binding(0) var<uniform> u: UiGlobals;

struct UiInput {
    @location(0) pos: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) col: vec4<f32>,
    @location(3) shape: f32,
    @location(4) clip: vec2<f32>,
    @location(5) clip_r: f32,
};

struct UiOutput {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) col: vec4<f32>,
    @location(2) shape: f32,
    @location(3) clip: vec2<f32>,
    @location(4) clip_r: f32,
};

@vertex
fn vs_main(v: UiInput) -> UiOutput {
    var out: UiOutput;
    let ndc = vec2<f32>(v.pos.x * u.screen.x + u.screen.z, v.pos.y * u.screen.y + u.screen.w);
    out.pos = vec4<f32>(ndc, 0.0, 1.0);
    out.uv = v.uv;
    out.col = v.col;
    out.shape = v.shape;
    out.clip = v.clip;
    out.clip_r = v.clip_r;
    return out;
}

fn sd_star(uv: vec2<f32>) -> f32 {
    let r = length(uv);
    let a = atan2(uv.y, uv.x) + 1.5707963;
    let f = 0.5 + 0.5 * cos(a * 5.0);
    let bound = 0.42 + 0.34 * f;
    return r - bound;
}

@fragment
fn fs_main(v: UiOutput) -> @location(0) vec4<f32> {
    if (v.clip_r > 0.0 && distance(v.clip, v.pos.xy) > v.clip_r) {
        discard;
    }

    let shape = v.shape;
    var alpha = 1.0;
    if (shape > 0.5 && shape < 1.5) {
        let r = length(v.uv);
        if (r > 1.02) { discard; }
        alpha = 1.0 - smoothstep(0.92, 1.0, r);
    } else if (shape > 1.5 && shape < 2.5) {
        let r = length(v.uv);
        let band = abs(r - 0.88);
        if (band > 0.1) { discard; }
        alpha = 1.0 - smoothstep(0.06, 0.1, band);
    } else if (shape > 2.5 && shape < 3.5) {
        let d = sd_star(v.uv);
        if (d > 0.06) { discard; }
        alpha = 1.0 - smoothstep(0.0, 0.06, d);
    } else if (shape > 3.5 && shape < 4.5) {
        let inside = (v.uv.y > -0.9) && (abs(v.uv.x) < (v.uv.y + 0.9) * 0.62);
        if (!inside) { discard; }
    }

    return vec4<f32>(v.col.rgb, v.col.a * alpha);
}
