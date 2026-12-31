use bytemuck::{Pod, Zeroable};
use std::time::Instant;
use wgpu::util::DeviceExt;
use winit::{
    event::{ElementState, Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    keyboard::{Key, NamedKey},
    window::{CursorGrabMode, Fullscreen, Window, WindowBuilder},
};

// ---------------------------------------------------------------------------
// Minimal math (column-major 4x4 matrices, right-handed)
// ---------------------------------------------------------------------------

type Mat4 = [[f32; 4]; 4];
type Vec3 = [f32; 3];

fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut result = [[0.0f32; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            let mut sum = 0.0;
            for i in 0..4 {
                sum += a[i][col] * b[row][i];
            }
            result[col][row] = sum;
        }
    }
    result
}

fn vec3_cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn vec3_normalize(v: Vec3) -> Vec3 {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len < 1e-6 {
        [0.0, 1.0, 0.0]
    } else {
        [v[0] / len, v[1] / len, v[2] / len]
    }
}

fn vec3_dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn mat4_look_to(eye: Vec3, dir: Vec3, up: Vec3) -> Mat4 {
    let f = vec3_normalize(dir);
    let s = vec3_normalize(vec3_cross(f, up));
    let u = vec3_cross(s, f);

    [
        [s[0], u[0], -f[0], 0.0],
        [s[1], u[1], -f[1], 0.0],
        [s[2], u[2], -f[2], 0.0],
        [-vec3_dot(s, eye), -vec3_dot(u, eye), vec3_dot(f, eye), 1.0],
    ]
}

fn mat4_perspective(fovy: f32, aspect: f32, near: f32, far: f32) -> Mat4 {
    let f = 1.0 / (fovy / 2.0).tan();
    let nf = 1.0 / (near - far);
    [
        [f / aspect, 0.0, 0.0, 0.0],
        [0.0, f, 0.0, 0.0],
        [0.0, 0.0, far * nf, -1.0],
        [0.0, 0.0, far * near * nf, 0.0],
    ]
}

// ---------------------------------------------------------------------------
// Vertex (position + normal + color)
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
struct Vertex {
    pos: [f32; 3],
    normal: [f32; 3],
    color: [f32; 3],
}

impl Vertex {
    fn new(pos: [f32; 3], normal: [f32; 3], color: [f32; 3]) -> Self {
        Self { pos, normal, color }
    }
}

// ---------------------------------------------------------------------------
// Camera
// ---------------------------------------------------------------------------

struct Camera {
    eye: Vec3,
    yaw: f32,
    pitch: f32,
    fovy: f32,
    aspect: f32,
    near: f32,
    far: f32,
}

impl Camera {
    fn new(aspect: f32) -> Self {
        Self {
            eye: [0.0, 3.0, 40.0],
            yaw: -std::f32::consts::FRAC_PI_2,
            pitch: -0.1,
            fovy: 60.0_f32.to_radians(),
            aspect,
            near: 0.1,
            far: 500.0,
        }
    }

    fn forward(&self) -> Vec3 {
        vec3_normalize([
            self.yaw.cos() * self.pitch.cos(),
            self.pitch.sin(),
            self.yaw.sin() * self.pitch.cos(),
        ])
    }

    fn view_proj(&self) -> Mat4 {
        let view = mat4_look_to(self.eye, self.forward(), [0.0, 1.0, 0.0]);
        let proj = mat4_perspective(self.fovy, self.aspect, self.near, self.far);
        mat4_mul(&proj, &view)
    }

    fn move_forward(&mut self, amount: f32) {
        let f = self.forward();
        let flat = vec3_normalize([f[0], 0.0, f[2]]);
        self.eye[0] += flat[0] * amount;
        self.eye[2] += flat[2] * amount;
    }

    fn move_right(&mut self, amount: f32) {
        let f = self.forward();
        let flat = vec3_normalize([f[0], 0.0, f[2]]);
        let right = vec3_normalize(vec3_cross(flat, [0.0, 1.0, 0.0]));
        self.eye[0] += right[0] * amount;
        self.eye[2] += right[2] * amount;
    }

    fn look(&mut self, dx: f32, dy: f32) {
        self.yaw += dx;
        self.pitch = (self.pitch + dy).clamp(-1.4, 1.4);
    }
}

// ---------------------------------------------------------------------------
// Scene geometry: a Japanese rural town
// ---------------------------------------------------------------------------

fn create_scene() -> (Vec<Vertex>, Vec<u16>) {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();

    let up = [0.0, 1.0, 0.0];

    // --- Ground plane (grass/dirt) ---
    let ground_color = [0.32, 0.40, 0.25];
    let gs = 300.0;
    let base = vertices.len() as u16;
    vertices.extend_from_slice(&[
        Vertex::new([-gs, 0.0, -gs], up, ground_color),
        Vertex::new([gs, 0.0, -gs], up, ground_color),
        Vertex::new([gs, 0.0, gs], up, ground_color),
        Vertex::new([-gs, 0.0, gs], up, ground_color),
    ]);
    indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);

    // --- Road down the center (along Z axis) ---
    let road_color = [0.18, 0.18, 0.20];
    let road_half_width = 4.0;
    let road_len = 150.0;
    let road_y = 0.02;
    let base = vertices.len() as u16;
    vertices.extend_from_slice(&[
        Vertex::new([-road_half_width, road_y, -road_len], up, road_color),
        Vertex::new([road_half_width, road_y, -road_len], up, road_color),
        Vertex::new([road_half_width, road_y, road_len], up, road_color),
        Vertex::new([-road_half_width, road_y, road_len], up, road_color),
    ]);
    indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);

    // --- Lane markings ---
    let line_color = [0.90, 0.90, 0.85];
    let dash_len = 3.0;
    let gap_len = 4.0;
    let line_half_width = 0.15;
    let mut z = -road_len;
    while z < road_len {
        let z_end = (z + dash_len).min(road_len);
        let base = vertices.len() as u16;
        vertices.extend_from_slice(&[
            Vertex::new([-line_half_width, road_y + 0.01, z], up, line_color),
            Vertex::new([line_half_width, road_y + 0.01, z], up, line_color),
            Vertex::new([line_half_width, road_y + 0.01, z_end], up, line_color),
            Vertex::new([-line_half_width, road_y + 0.01, z_end], up, line_color),
        ]);
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        z += dash_len + gap_len;
    }

    fn add_box(
        vertices: &mut Vec<Vertex>,
        indices: &mut Vec<u16>,
        center: [f32; 3],
        size: [f32; 3],
        color: [f32; 3],
    ) {
        let [cx, cy, cz] = center;
        let [sx, sy, sz] = size;
        let (hx, hy, hz) = (sx / 2.0, sy / 2.0, sz / 2.0);

        let corners = [
            [cx - hx, cy - hy, cz - hz],
            [cx + hx, cy - hy, cz - hz],
            [cx + hx, cy + hy, cz - hz],
            [cx - hx, cy + hy, cz - hz],
            [cx - hx, cy - hy, cz + hz],
            [cx + hx, cy - hy, cz + hz],
            [cx + hx, cy + hy, cz + hz],
            [cx - hx, cy + hy, cz + hz],
        ];

        let faces: [([usize; 4], Vec3); 6] = [
            ([0, 1, 2, 3], [0.0, 0.0, -1.0]),
            ([5, 4, 7, 6], [0.0, 0.0, 1.0]),
            ([4, 0, 3, 7], [-1.0, 0.0, 0.0]),
            ([1, 5, 6, 2], [1.0, 0.0, 0.0]),
            ([3, 2, 6, 7], [0.0, 1.0, 0.0]),
            ([4, 5, 1, 0], [0.0, -1.0, 0.0]),
        ];

        for (corner_idx, normal) in &faces {
            let face_base = vertices.len() as u16;
            for &ci in corner_idx {
                vertices.push(Vertex::new(corners[ci], *normal, color));
            }
            indices.extend_from_slice(&[
                face_base,
                face_base + 1,
                face_base + 2,
                face_base,
                face_base + 2,
                face_base + 3,
            ]);
        }
    }

    fn add_tree(
        vertices: &mut Vec<Vertex>,
        indices: &mut Vec<u16>,
        x: f32,
        z: f32,
        scale: f32,
    ) {
        let trunk_color = [0.35, 0.22, 0.12];
        let leaf_color = [0.20, 0.45, 0.18];
        let trunk_h = 2.0 * scale;
        let leaf_h = 3.0 * scale;
        add_box(vertices, indices, [x, trunk_h / 2.0, z], [0.4 * scale, trunk_h, 0.4 * scale], trunk_color);
        add_box(vertices, indices, [x, trunk_h + leaf_h / 2.0, z], [2.0 * scale, leaf_h, 2.0 * scale], leaf_color);
    }

    let wood_brown = [0.45, 0.32, 0.20];
    let plaster_cream = [0.85, 0.80, 0.70];
    let dark_roof = [0.20, 0.20, 0.22];
    let concrete_gray = [0.55, 0.55, 0.55];
    let brick_red = [0.55, 0.28, 0.22];

    // Left side buildings
    for i in 0..6 {
        let z = -30.0 + i as f32 * 12.0;
        let h = 4.0 + (i % 3) as f32 * 2.0;
        let color = match i % 4 {
            0 => wood_brown,
            1 => plaster_cream,
            2 => brick_red,
            _ => concrete_gray,
        };
        add_box(&mut vertices, &mut indices, [-14.0, h / 2.0, z], [10.0, h, 8.0], color);
        add_box(&mut vertices, &mut indices, [-14.0, h + 0.4, z], [11.0, 0.8, 9.0], dark_roof);
    }

    // Right side buildings
    for i in 0..6 {
        let z = -30.0 + i as f32 * 12.0;
        let h = 3.5 + (i % 2) as f32 * 3.0;
        let color = match i % 3 {
            0 => plaster_cream,
            1 => concrete_gray,
            _ => wood_brown,
        };
        add_box(&mut vertices, &mut indices, [14.0, h / 2.0, z], [10.0, h, 8.0], color);
        add_box(&mut vertices, &mut indices, [14.0, h + 0.4, z], [11.0, 0.8, 9.0], dark_roof);
    }

    // Torii gate
    let torii_red = [0.75, 0.20, 0.15];
    add_box(&mut vertices, &mut indices, [-4.0, 4.0, 60.0], [1.0, 8.0, 1.0], torii_red);
    add_box(&mut vertices, &mut indices, [4.0, 4.0, 60.0], [1.0, 8.0, 1.0], torii_red);
    add_box(&mut vertices, &mut indices, [0.0, 8.5, 60.0], [10.0, 0.8, 1.2], torii_red);
    add_box(&mut vertices, &mut indices, [0.0, 7.0, 60.0], [8.0, 0.4, 0.8], torii_red);

    // Utility poles
    let pole_gray = [0.40, 0.40, 0.42];
    for i in 0..6 {
        let z = -25.0 + i as f32 * 15.0;
        add_box(&mut vertices, &mut indices, [-7.0, 5.0, z], [0.3, 10.0, 0.3], pole_gray);
        add_box(&mut vertices, &mut indices, [7.0, 5.0, z], [0.3, 10.0, 0.3], pole_gray);
        add_box(&mut vertices, &mut indices, [-7.0, 9.0, z], [2.0, 0.2, 0.2], pole_gray);
        add_box(&mut vertices, &mut indices, [7.0, 9.0, z], [2.0, 0.2, 0.2], pole_gray);
    }

    // Trees
    let tree_positions = [
        (-25.0, -40.0, 1.2),
        (25.0, -35.0, 1.0),
        (-28.0, -10.0, 1.4),
        (28.0, -5.0, 1.1),
        (-25.0, 20.0, 1.3),
        (25.0, 25.0, 0.9),
        (-30.0, 45.0, 1.5),
        (30.0, 50.0, 1.2),
        (-20.0, -60.0, 1.0),
        (20.0, -55.0, 1.3),
    ];
    for (x, z, s) in tree_positions {
        add_tree(&mut vertices, &mut indices, x, z, s);
    }

    // Small shrine
    add_box(&mut vertices, &mut indices, [0.0, 2.0, -50.0], [6.0, 4.0, 6.0], wood_brown);
    add_box(&mut vertices, &mut indices, [0.0, 4.5, -50.0], [7.0, 1.0, 7.0], dark_roof);

    (vertices, indices)
}

// ---------------------------------------------------------------------------
// Shaders (WGSL)
// ---------------------------------------------------------------------------

// Scene shader with fog + procedural building windows
const SCENE_SHADER: &str = r#"
struct Uniforms {
    view_proj: mat4x4<f32>,
    camera_pos: vec4<f32>,
    light_dir: vec4<f32>,
    fog_color: vec4<f32>,
    fog_params: vec4<f32>,
};

@group(0) @binding(0)
var<uniform> uniforms: Uniforms;

struct VertexInput {
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec3<f32>,
};

struct VertexOutput {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) color: vec3<f32>,
    @location(2) world_pos: vec3<f32>,
};

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    out.clip_pos = uniforms.view_proj * vec4<f32>(in.pos, 1.0);
    out.normal = in.normal;
    out.color = in.color;
    out.world_pos = in.pos;
    return out;
}

// Simple hash for procedural variation
fn hash21(p: vec2<f32>) -> f32 {
    var p3 = fract(vec3<f32>(p.xyx) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let light_dir = normalize(uniforms.light_dir.xyz);
    let normal = normalize(in.normal);
    let diffuse = max(dot(normal, -light_dir), 0.0);
    let ambient = 0.35;
    let brightness = ambient + diffuse * 0.65;
    var base_color = in.color * brightness;

    // Procedural windows on vertical walls (buildings)
    // Only apply to near-vertical surfaces (|normal.y| < 0.5)
    if abs(normal.y) < 0.5 {
        let wp = in.world_pos;
        // Window grid: every 3 units vertically, every 2.5 horizontally
        let cell = vec2<f32>(wp.x + wp.z, wp.y) / vec2<f32>(2.5, 3.0);
        let cell_id = floor(cell);
        let cell_uv = fract(cell);
        // Window occupies center 60% of each cell, between y=0.15 and y=0.85 of building height
        let in_window_x = cell_uv.x > 0.2 && cell_uv.x < 0.8;
        let in_window_y = cell_uv.y > 0.15 && cell_uv.y < 0.75;
        let h = hash21(cell_id);
        let has_window = h > 0.3; // 70% of cells have windows
        if in_window_x && in_window_y && has_window && wp.y > 1.0 {
            // Dark window glass with slight blue tint
            let glass = vec3<f32>(0.12, 0.15, 0.20) * brightness;
            base_color = mix(base_color, glass, 0.85);
        }
    }

    // Asphalt noise on road (dark, near-horizontal, low y)
    if abs(normal.y) > 0.9 && in.world_pos.y < 0.1 {
        let n = hash21(floor(in.world_pos.xz * 4.0));
        base_color *= 0.85 + n * 0.3;
    }

    // Grass variation
    if abs(normal.y) > 0.9 && in.world_pos.y < 0.1 && abs(in.world_pos.x) > 5.0 {
        let n = hash21(floor(in.world_pos.xz * 2.0));
        base_color *= 0.9 + n * 0.2;
    }

    // Fog
    let dist = length(in.world_pos - uniforms.camera_pos.xyz);
    let fog_near = uniforms.fog_params.x;
    let fog_far = uniforms.fog_params.y;
    let fog_factor = clamp((dist - fog_near) / (fog_far - fog_near), 0.0, 1.0);
    let fog_color = uniforms.fog_color.xyz;
    base_color = mix(base_color, fog_color, fog_factor);

    return vec4<f32>(base_color, 1.0);
}
"#;

// Sky shader: fullscreen triangle with vertical gradient + sun
const SKY_SHADER: &str = r#"
struct SkyUniforms {
    inv_view_proj: mat4x4<f32>,
    camera_pos: vec4<f32>,
    sun_dir: vec4<f32>,
};

@group(0) @binding(0)
var<uniform> uniforms: SkyUniforms;

struct VertexOutput {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) idx: u32) -> VertexOutput {
    var out: VertexOutput;
    // Fullscreen triangle
    var positions = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0),
    );
    let pos = positions[idx];
    out.clip_pos = vec4<f32>(pos, 0.999, 1.0);
    out.uv = pos * 0.5 + 0.5;
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    // Reconstruct ray direction from screen UV
    let ndc = vec4<f32>(in.uv.x * 2.0 - 1.0, (1.0 - in.uv.y) * 2.0 - 1.0, 1.0, 1.0);
    let world = uniforms.inv_view_proj * ndc;
    let world_pos = world.xyz / world.w;
    let ray_dir = normalize(world_pos - uniforms.camera_pos.xyz);

    let up = ray_dir.y;

    // Sky gradient: horizon (warm) to zenith (blue)
    let horizon = vec3<f32>(0.75, 0.82, 0.90);
    let zenith = vec3<f32>(0.25, 0.50, 0.85);
    let t = clamp(up * 1.5 + 0.1, 0.0, 1.0);
    var sky = mix(horizon, zenith, t);

    // Below horizon: fade to fog/ground haze
    if up < 0.0 {
        let ground_haze = vec3<f32>(0.55, 0.62, 0.55);
        sky = mix(horizon, ground_haze, clamp(-up * 3.0, 0.0, 1.0));
    }

    // Sun disc
    let sun_dir = normalize(uniforms.sun_dir.xyz);
    let sun_dot = dot(ray_dir, sun_dir);
    let sun = smoothstep(0.995, 0.999, sun_dot);
    let sun_glow = smoothstep(0.95, 0.999, sun_dot) * 0.3;
    sky += vec3<f32>(1.0, 0.95, 0.80) * sun * 2.0;
    sky += vec3<f32>(1.0, 0.90, 0.70) * sun_glow;

    return vec4<f32>(sky, 1.0);
}
"#;

// ---------------------------------------------------------------------------
// Uniforms
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
struct Uniforms {
    view_proj: Mat4,
    camera_pos: [f32; 4],
    light_dir: [f32; 4],
    fog_color: [f32; 4],
    fog_params: [f32; 4],
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
struct SkyUniforms {
    inv_view_proj: Mat4,
    camera_pos: [f32; 4],
    sun_dir: [f32; 4],
}

// ---------------------------------------------------------------------------
// Matrix inverse (for sky ray reconstruction)
// ---------------------------------------------------------------------------

fn mat4_inverse(m: &Mat4) -> Mat4 {
    // Gauss-Jordan elimination
    let mut a = *m;
    let mut inv_result = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    for col in 0..4 {
        // Find pivot
        let mut pivot = col;
        for row in col..4 {
            if a[row][col].abs() > a[pivot][col].abs() {
                pivot = row;
            }
        }
        // Swap rows
        if pivot != col {
            for k in 0..4 {
                let tmp = a[col][k];
                a[col][k] = a[pivot][k];
                a[pivot][k] = tmp;
                let tmp2 = inv_result[col][k];
                inv_result[col][k] = inv_result[pivot][k];
                inv_result[pivot][k] = tmp2;
            }
        }
        // Scale pivot row
        let pivot_val = a[col][col];
        if pivot_val.abs() < 1e-10 {
            continue;
        }
        for k in 0..4 {
            a[col][k] /= pivot_val;
            inv_result[col][k] /= pivot_val;
        }
        // Eliminate other rows
        for row in 0..4 {
            if row != col {
                let factor = a[row][col];
                for k in 0..4 {
                    a[row][k] -= factor * a[col][k];
                    inv_result[row][k] -= factor * inv_result[col][k];
                }
            }
        }
    }
    inv_result
}

// ---------------------------------------------------------------------------
// Wgpu state
// ---------------------------------------------------------------------------

struct State<'a> {
    surface: wgpu::Surface<'a>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    size: winit::dpi::PhysicalSize<u32>,
    scene_pipeline: wgpu::RenderPipeline,
    sky_pipeline: wgpu::RenderPipeline,
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    index_count: u32,
    uniform_buffer: wgpu::Buffer,
    uniform_bind_group: wgpu::BindGroup,
    sky_uniform_buffer: wgpu::Buffer,
    sky_bind_group: wgpu::BindGroup,
    depth_texture: wgpu::TextureView,
    depth_texture_owned: wgpu::Texture,
}

impl State<'_> {
    fn create_depth_texture(
        device: &wgpu::Device,
        config: &wgpu::SurfaceConfiguration,
    ) -> (wgpu::Texture, wgpu::TextureView) {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Depth Texture"),
            size: wgpu::Extent3d {
                width: config.width,
                height: config.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        (texture, view)
    }
}

impl<'a> State<'a> {
    async fn new(window: &'a Window) -> Self {
        let size = window.inner_size();

        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            ..Default::default()
        });

        let surface = instance.create_surface(window).unwrap();

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::default(),
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .unwrap();

        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    label: None,
                    required_features: wgpu::Features::empty(),
                    required_limits: wgpu::Limits::default(),
                },
                None,
            )
            .await
            .unwrap();

        let surface_caps = surface.get_capabilities(&adapter);
        let surface_format = surface_caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(surface_caps.formats[0]);

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width: size.width,
            height: size.height,
            present_mode: surface_caps.present_modes[0],
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);

        let (depth_texture_owned, depth_texture) = Self::create_depth_texture(&device, &config);

        // --- Scene pipeline ---
        let scene_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Scene Shader"),
            source: wgpu::ShaderSource::Wgsl(SCENE_SHADER.into()),
        });

        let uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: std::mem::size_of::<Uniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let uniform_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: None,
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });

        let uniform_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &uniform_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform_buffer.as_entire_binding(),
            }],
        });

        let scene_pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: None,
                bind_group_layouts: &[&uniform_bind_group_layout],
                push_constant_ranges: &[],
            });

        let scene_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Scene Pipeline"),
            layout: Some(&scene_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &scene_shader,
                entry_point: "vs_main",
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Vertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &[
                        wgpu::VertexAttribute {
                            offset: 0,
                            format: wgpu::VertexFormat::Float32x3,
                            shader_location: 0,
                        },
                        wgpu::VertexAttribute {
                            offset: 12,
                            format: wgpu::VertexFormat::Float32x3,
                            shader_location: 1,
                        },
                        wgpu::VertexAttribute {
                            offset: 24,
                            format: wgpu::VertexFormat::Float32x3,
                            shader_location: 2,
                        },
                    ],
                }],
            },
            fragment: Some(wgpu::FragmentState {
                module: &scene_shader,
                entry_point: "fs_main",
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
                polygon_mode: wgpu::PolygonMode::Fill,
                unclipped_depth: false,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview: None,
        });

        // --- Sky pipeline ---
        let sky_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Sky Shader"),
            source: wgpu::ShaderSource::Wgsl(SKY_SHADER.into()),
        });

        let sky_uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: std::mem::size_of::<SkyUniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let sky_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: None,
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });

        let sky_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &sky_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: sky_uniform_buffer.as_entire_binding(),
            }],
        });

        let sky_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[&sky_bind_group_layout],
            push_constant_ranges: &[],
        });

        let sky_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Sky Pipeline"),
            layout: Some(&sky_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &sky_shader,
                entry_point: "vs_main",
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &sky_shader,
                entry_point: "fs_main",
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
                polygon_mode: wgpu::PolygonMode::Fill,
                unclipped_depth: false,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: false,
                depth_compare: wgpu::CompareFunction::Always,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview: None,
        });

        let (vertices, indices) = create_scene();

        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Vertex Buffer"),
            contents: bytemuck::cast_slice(&vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });

        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Index Buffer"),
            contents: bytemuck::cast_slice(&indices),
            usage: wgpu::BufferUsages::INDEX,
        });

        Self {
            surface,
            device,
            queue,
            config,
            size,
            scene_pipeline,
            sky_pipeline,
            vertex_buffer,
            index_buffer,
            index_count: indices.len() as u32,
            uniform_buffer,
            uniform_bind_group,
            sky_uniform_buffer,
            sky_bind_group,
            depth_texture,
            depth_texture_owned,
        }
    }

    fn resize(&mut self, new_size: winit::dpi::PhysicalSize<u32>) {
        if new_size.width > 0 && new_size.height > 0 {
            self.size = new_size;
            self.config.width = new_size.width;
            self.config.height = new_size.height;
            self.surface.configure(&self.device, &self.config);
            let (owned, view) = Self::create_depth_texture(&self.device, &self.config);
            self.depth_texture_owned = owned;
            self.depth_texture = view;
        }
    }

    fn update(&mut self, camera: &Camera) {
        let view_proj = camera.view_proj();
        let uniforms = Uniforms {
            view_proj,
            camera_pos: [camera.eye[0], camera.eye[1], camera.eye[2], 1.0],
            light_dir: [0.5, -1.0, 0.3, 0.0],
            fog_color: [0.75, 0.82, 0.90, 1.0],
            fog_params: [40.0, 180.0, 0.0, 0.0],
        };
        self.queue
            .write_buffer(&self.uniform_buffer, 0, bytemuck::bytes_of(&uniforms));

        let inv_view_proj = mat4_inverse(&view_proj);
        let sun_dir = [0.5f32, 0.7, 0.3, 0.0];
        let sun_len = (sun_dir[0] * sun_dir[0] + sun_dir[1] * sun_dir[1] + sun_dir[2] * sun_dir[2])
            .sqrt();
        let sky_uniforms = SkyUniforms {
            inv_view_proj,
            camera_pos: [camera.eye[0], camera.eye[1], camera.eye[2], 1.0],
            sun_dir: [
                sun_dir[0] / sun_len,
                sun_dir[1] / sun_len,
                sun_dir[2] / sun_len,
                0.0,
            ],
        };
        self.queue
            .write_buffer(&self.sky_uniform_buffer, 0, bytemuck::bytes_of(&sky_uniforms));
    }

    fn render(&mut self) -> Result<(), wgpu::SurfaceError> {
        let output = self.surface.get_current_texture()?;
        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });

        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.53,
                            g: 0.80,
                            b: 0.92,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_texture,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });

            // Sky first (no depth write, always passes)
            render_pass.set_pipeline(&self.sky_pipeline);
            render_pass.set_bind_group(0, &self.sky_bind_group, &[]);
            render_pass.draw(0..3, 0..1);

            // Scene on top
            render_pass.set_pipeline(&self.scene_pipeline);
            render_pass.set_bind_group(0, &self.uniform_bind_group, &[]);
            render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
            render_pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint16);
            render_pass.draw_indexed(0..self.index_count, 0, 0..1);
        }

        self.queue.submit(std::iter::once(encoder.finish()));
        output.present();
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Main
// ---------------------------------------------------------------------------

fn main() {
    let event_loop = EventLoop::new().unwrap();
    let window = WindowBuilder::new()
        .with_title("Rust + wgpu | Japanese Rural Town")
        .with_inner_size(winit::dpi::LogicalSize::new(1280, 720))
        .build(&event_loop)
        .unwrap();

    // Leak the window to get a 'static reference so State can borrow it
    let window: &'static Window = Box::leak(Box::new(window));

    // Capture cursor for mouse look
    let _ = window.set_cursor_grab(CursorGrabMode::Confined);
    window.set_cursor_visible(false);

    let mut state = pollster::block_on(State::new(window));
    let mut camera = Camera::new(1280.0 / 720.0);
    let mut last_frame = Instant::now();
    let mut keys: std::collections::HashSet<Key> = std::collections::HashSet::new();
    let mut fullscreen = false;
    let mut cursor_grabbed = true;
    let mut last_cursor_pos: Option<(f64, f64)> = None;

    event_loop.run(move |event, elwt| {
        elwt.set_control_flow(ControlFlow::Poll);
        match event {
            Event::WindowEvent {
                event: ref ev,
                window_id,
            } if window_id == window.id() => match ev {
                WindowEvent::CloseRequested => elwt.exit(),
                WindowEvent::Resized(physical_size) => {
                    state.resize(*physical_size);
                    camera.aspect = physical_size.width as f32 / physical_size.height as f32;
                }
                WindowEvent::Focused(focused) => {
                    if *focused && !cursor_grabbed {
                        let _ = window.set_cursor_grab(CursorGrabMode::Confined);
                        window.set_cursor_visible(false);
                        cursor_grabbed = true;
                        last_cursor_pos = None;
                    } else if !*focused && cursor_grabbed {
                        let _ = window.set_cursor_grab(CursorGrabMode::None);
                        window.set_cursor_visible(true);
                        cursor_grabbed = false;
                    }
                }
                WindowEvent::CursorMoved { position, .. } => {
                    if cursor_grabbed {
                        if let Some((last_x, last_y)) = last_cursor_pos {
                            let dx = (position.x - last_x) as f32;
                            let dy = (position.y - last_y) as f32;
                            let sens = 0.003;
                            camera.look(dx * sens, -dy * sens);
                        }
                        last_cursor_pos = Some((position.x, position.y));
                    }
                }
                WindowEvent::MouseInput { state, .. } => {
                    if *state == ElementState::Pressed && !cursor_grabbed {
                        let _ = window.set_cursor_grab(CursorGrabMode::Confined);
                        window.set_cursor_visible(false);
                        cursor_grabbed = true;
                        last_cursor_pos = None;
                    }
                }
                WindowEvent::KeyboardInput { event, .. } => {
                    let logical_key = event.logical_key.clone();
                    match event.state {
                        ElementState::Pressed => {
                            if !event.repeat
                                && matches!(&logical_key, Key::Named(NamedKey::F11))
                            {
                                fullscreen = !fullscreen;
                                if fullscreen {
                                    window.set_fullscreen(Some(Fullscreen::Borderless(
                                        window.current_monitor(),
                                    )));
                                } else {
                                    window.set_fullscreen(None);
                                }
                            }
                            // ESC releases cursor
                            if matches!(&logical_key, Key::Named(NamedKey::Escape)) && cursor_grabbed
                            {
                                let _ = window.set_cursor_grab(CursorGrabMode::None);
                                window.set_cursor_visible(true);
                                cursor_grabbed = false;
                            }
                            keys.insert(logical_key);
                        }
                        ElementState::Released => {
                            keys.remove(&logical_key);
                        }
                    }
                }
                WindowEvent::RedrawRequested => {
                    let now = Instant::now();
                    let dt = now.duration_since(last_frame).as_secs_f32();
                    last_frame = now;

                    let speed = 10.0 * dt;
                    if keys.contains(&Key::Character("w".into())) {
                        camera.move_forward(speed);
                    }
                    if keys.contains(&Key::Character("s".into())) {
                        camera.move_forward(-speed);
                    }
                    if keys.contains(&Key::Character("a".into())) {
                        camera.move_right(-speed);
                    }
                    if keys.contains(&Key::Character("d".into())) {
                        camera.move_right(speed);
                    }
                    if keys.contains(&Key::Character("q".into())) {
                        camera.eye[1] -= speed;
                    }
                    if keys.contains(&Key::Character("e".into())) {
                        camera.eye[1] += speed;
                    }

                    state.update(&camera);
                    match state.render() {
                        Ok(_) => {}
                        Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                            state.resize(state.size);
                        }
                        Err(e) => eprintln!("Render error: {:?}", e),
                    }

                    window.request_redraw();
                }
                _ => {}
            },
            Event::AboutToWait => {
                window.request_redraw();
            }
            _ => {}
        }
    })
    .unwrap();
}
