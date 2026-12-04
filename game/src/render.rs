use std::num::NonZeroU64;
use std::sync::Arc;
use std::time::Instant;

use wgpu::util::DeviceExt;
use winit::window::Window;

use crate::city::City;
use crate::game::World;
use crate::mesh::{identity_instance, Instance, Mesh, INSTANCE_SIZE, VERTEX_SIZE};
use crate::ui::{ui_bytes, UI_VERTEX_SIZE};

const SCENE_WGSL: &str = include_str!("shaders/scene.wgsl");
const SKY_WGSL: &str = include_str!("shaders/sky.wgsl");
const UI_WGSL: &str = include_str!("shaders/ui.wgsl");

/// view_proj, cam basis, sun, sky, misc — 256 bytes, all vec4/mat4 aligned.
#[repr(C)]
#[derive(Clone, Copy)]
struct Globals {
    view_proj: [[f32; 4]; 4],
    cam_pos: [f32; 4],
    cam_right: [f32; 4],
    cam_up: [f32; 4],
    cam_fwd: [f32; 4],
    sun_dir: [f32; 4],
    sun_color: [f32; 4],
    ambient: [f32; 4],
    zenith: [f32; 4],
    horizon: [f32; 4],
    misc: [f32; 4],
    fog_color: [f32; 4],
    misc2: [f32; 4],
}

const GLOBALS_SIZE: u64 = 256;

#[repr(C)]
#[derive(Clone, Copy)]
struct UiGlobals {
    screen: [f32; 4],
}

const MAX_INSTANCES: usize = 4096;

#[derive(Default)]
pub struct TouchState {
    pub touch_count: usize,
    pub last_pos: Option<winit::dpi::PhysicalPosition<f64>>,
    pub start_time: Option<Instant>,
    pub moved: f32,
}

pub struct GpuMesh {
    vb: wgpu::Buffer,
    ib: wgpu::Buffer,
    index_count: u32,
}

impl GpuMesh {
    fn from_mesh(device: &wgpu::Device, mesh: &Mesh) -> GpuMesh {
        GpuMesh {
            vb: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: None,
                contents: mesh.as_bytes(),
                usage: wgpu::BufferUsages::VERTEX,
            }),
            ib: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: None,
                contents: bytemuck_idx(&mesh.idx),
                usage: wgpu::BufferUsages::INDEX,
            }),
            index_count: mesh.idx.len() as u32,
        }
    }
}

fn bytemuck_idx(idx: &[u32]) -> &[u8] {
    unsafe {
        std::slice::from_raw_parts(idx.as_ptr() as *const u8, idx.len() * 4)
    }
}

pub struct State {
    pub window: Arc<Window>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,

    scene_pipeline: wgpu::RenderPipeline,
    sky_pipeline: wgpu::RenderPipeline,
    ui_pipeline: wgpu::RenderPipeline,
    scene_bg: wgpu::BindGroup,
    ui_bg: wgpu::BindGroup,
    globals_buf: wgpu::Buffer,
    ui_globals_buf: wgpu::Buffer,
    depth_view: wgpu::TextureView,

    city_mesh: GpuMesh,
    car_mesh: GpuMesh,
    ped_mesh: GpuMesh,
    pickup_mesh: GpuMesh,

    instance_buf: wgpu::Buffer,
    ui_vb: wgpu::Buffer,
    ui_ib: wgpu::Buffer,
    staging_instances: Vec<Instance>,

    pub world: World,
    pub touch_state: TouchState,
    last_frame: Instant,
    fps: f32,
    size: (u32, u32),
}

fn vertex_layouts() -> [wgpu::VertexBufferLayout<'static>; 2] {
    [
        wgpu::VertexBufferLayout {
            array_stride: VERTEX_SIZE,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32x3,
                    offset: 0,
                    shader_location: 0,
                },
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32x3,
                    offset: 12,
                    shader_location: 1,
                },
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32x3,
                    offset: 24,
                    shader_location: 2,
                },
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32,
                    offset: 36,
                    shader_location: 3,
                },
            ],
        },
        wgpu::VertexBufferLayout {
            array_stride: INSTANCE_SIZE,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &[
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32x4,
                    offset: 0,
                    shader_location: 4,
                },
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32x4,
                    offset: 16,
                    shader_location: 5,
                },
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32x4,
                    offset: 32,
                    shader_location: 6,
                },
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32x4,
                    offset: 48,
                    shader_location: 7,
                },
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32x4,
                    offset: 64,
                    shader_location: 8,
                },
            ],
        },
    ]
}

fn ui_layout() -> wgpu::VertexBufferLayout<'static> {
    wgpu::VertexBufferLayout {
        array_stride: UI_VERTEX_SIZE,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &[
            wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x2, offset: 0, shader_location: 0 },
            wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x2, offset: 8, shader_location: 1 },
            wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 16, shader_location: 2 },
            wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32, offset: 32, shader_location: 3 },
            wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x2, offset: 36, shader_location: 4 },
            wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32, offset: 44, shader_location: 5 },
        ],
    }
}

impl State {
    pub async fn new_async(window: Arc<Window>) -> Result<State, String> {
        let size = window.inner_size();
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::VULKAN | wgpu::Backends::GL,
            ..Default::default()
        });
        let surface = instance
            .create_surface(window.clone())
            .map_err(|e| e.to_string())?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::LowPower,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .map_err(|e| format!("no suitable GPU adapter: {}", e))?;

        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("main device"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::downlevel_defaults(),
                memory_hints: wgpu::MemoryHints::default(),
                trace: wgpu::Trace::Off,
            })
            .await
            .map_err(|e| e.to_string())?;

        let caps = surface.get_capabilities(&adapter);
        let format = caps
            .formats
            .iter()
            .find(|f| f.is_srgb())
            .copied()
            .unwrap_or(caps.formats[0]);
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::Fifo,
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);

        let globals_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: GLOBALS_SIZE,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let ui_globals_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let scene_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: NonZeroU64::new(GLOBALS_SIZE),
                },
                count: None,
            }],
        });
        let scene_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &scene_bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: globals_buf.as_entire_binding(),
            }],
        });
        let ui_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &scene_bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: ui_globals_buf.as_entire_binding(),
            }],
        });

        let scene_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("scene"),
            source: wgpu::ShaderSource::Wgsl(SCENE_WGSL.into()),
        });
        let sky_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("sky"),
            source: wgpu::ShaderSource::Wgsl(SKY_WGSL.into()),
        });
        let ui_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("ui"),
            source: wgpu::ShaderSource::Wgsl(UI_WGSL.into()),
        });

        let layouts = vertex_layouts();
        let scene_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("scene"),
            layout: Some(&device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: None,
                bind_group_layouts: &[&scene_bgl],
                push_constant_ranges: &[],
            })),
            vertex: wgpu::VertexState {
                module: &scene_module,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &layouts,
            },
            fragment: Some(wgpu::FragmentState {
                module: &scene_module,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                cull_mode: Some(wgpu::Face::Back),
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth24Plus,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::LessEqual,
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            multiview: None,
            cache: None,
        });

        let sky_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("sky"),
            layout: Some(&device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: None,
                bind_group_layouts: &[&scene_bgl],
                push_constant_ranges: &[],
            })),
            vertex: wgpu::VertexState {
                module: &sky_module,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &sky_module,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth24Plus,
                depth_write_enabled: false,
                depth_compare: wgpu::CompareFunction::Always,
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            multiview: None,
            cache: None,
        });

        let ui_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("ui"),
            layout: Some(&device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: None,
                bind_group_layouts: &[&scene_bgl],
                push_constant_ranges: &[],
            })),
            vertex: wgpu::VertexState {
                module: &ui_module,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[ui_layout()],
            },
            fragment: Some(wgpu::FragmentState {
                module: &ui_module,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview: None,
            cache: None,
        });

        let city = City::generate(20241117);
        let city_mesh = GpuMesh::from_mesh(&device, &city.mesh);
        let (car_m, ped_m, pickup_m) = crate::entities::meshes();
        let car_mesh = GpuMesh::from_mesh(&device, &car_m);
        let ped_mesh = GpuMesh::from_mesh(&device, &ped_m);
        let pickup_mesh = GpuMesh::from_mesh(&device, &pickup_m);

        let instance_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("instances"),
            size: INSTANCE_SIZE * MAX_INSTANCES as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let ui_vb = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("ui verts"),
            size: UI_VERTEX_SIZE * crate::ui::MAX_UI_VERTS as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let ui_ib = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("ui idx"),
            size: 4 * (crate::ui::MAX_UI_VERTS as u64 * 3 / 2),
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let world = World::new(20241117);
        let depth_view = create_depth(&device, config.width, config.height);

        Ok(State {
            window,
            device,
            queue,
            surface,
            config,
            scene_pipeline,
            sky_pipeline,
            ui_pipeline,
            scene_bg,
            ui_bg,
            globals_buf,
            ui_globals_buf,
            depth_view,
            city_mesh,
            car_mesh,
            ped_mesh,
            pickup_mesh,
            instance_buf,
            ui_vb,
            ui_ib,
            staging_instances: Vec::with_capacity(1024),
            world,
            touch_state: TouchState::default(),
            last_frame: Instant::now(),
            fps: 60.0,
            size: (size.width.max(1), size.height.max(1)),
        })
    }

    pub fn new(window: Arc<Window>) -> Result<State, String> {
        pollster::block_on(Self::new_async(window))
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);
        self.depth_view = create_depth(&self.device, width, height);
        self.size = (width, height);
    }

    pub fn redraw(&mut self) {
        let now = Instant::now();
        let dt = (now - self.last_frame).as_secs_f32().clamp(0.0001, 0.05);
        self.last_frame = now;
        self.fps = self.fps * 0.95 + (1.0 / dt) * 0.05;

        self.world.update(dt);
        self.draw_frame();
        self.window.request_redraw();
    }

    fn draw_frame(&mut self) {
        let frame = match self.surface.get_current_texture() {
            Ok(f) => f,
            Err(_) => {
                self.surface.configure(&self.device, &self.config);
                match self.surface.get_current_texture() {
                    Ok(f) => f,
                    Err(e) => {
                        eprintln!("surface error: {}", e);
                        return;
                    }
                }
            }
        };
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let (w, h) = self.size;
        let aspect = w as f32 / h as f32;

        // Camera + globals.
        let eye = self.world.cam_pos;
        let look = self.world.cam_look;
        let proj = crate::math::Mat4::perspective(62.0f32.to_radians(), aspect, 0.5, 1200.0);
        let view_m = crate::math::Mat4::look_at(eye, look, crate::math::Vec3::UP);
        let vp = proj.mul(&view_m);
        let fwd = (look - eye).normalize();
        let right = fwd.cross(crate::math::Vec3::UP).normalize();
        let up = right.cross(fwd);
        let sky = self.world.sky();

        let globals = Globals {
            view_proj: to_columns(vp),
            cam_pos: [eye.x, eye.y, eye.z, 1.0],
            cam_right: [right.x, right.y, right.z, 0.0],
            cam_up: [up.x, up.y, up.z, 0.0],
            cam_fwd: [fwd.x, fwd.y, fwd.z, 0.0],
            sun_dir: [sky.sun_dir.x, sky.sun_dir.y, sky.sun_dir.z, 0.0],
            sun_color: [sky.sun_color.x, sky.sun_color.y, sky.sun_color.z, 0.0],
            ambient: [sky.ambient.x, sky.ambient.y, sky.ambient.z, 0.0],
            zenith: [sky.zenith.x, sky.zenith.y, sky.zenith.z, 0.0],
            horizon: [sky.horizon.x, sky.horizon.y, sky.horizon.z, 0.0],
            misc: [(62.0f32.to_radians() * 0.5).tan(), aspect, sky.night, self.world.time],
            fog_color: [sky.horizon.x, sky.horizon.y, sky.horizon.z, 0.0],
            misc2: [6.0e-6, 0.0, 0.0, 0.0],
        };
        self.queue.write_buffer(&self.globals_buf, 0, struct_bytes(&globals));
        let ui_globals = UiGlobals {
            screen: [2.0 / w as f32, -2.0 / h as f32, -1.0, 1.0],
        };
        self.queue
            .write_buffer(&self.ui_globals_buf, 0, struct_bytes(&ui_globals));

        // Instance staging: [identity, player stuff, cars, peds, pickups].
        let st = &mut self.staging_instances;
        st.clear();
        st.push(identity_instance());

        let car_base = st.len() as u32;
        if !self.world.on_foot {
            st.push(self.world.car.instance(self.world.time));
        }
        for t in &self.world.traffic {
            st.push(t.instance(self.world.time));
        }
        for p in &self.world.police {
            st.push(p.instance(self.world.time));
        }
        let car_count = st.len() as u32 - car_base;

        let ped_base = st.len() as u32;
        if self.world.on_foot {
            st.push(self.world.player_instance());
        }
        for p in &self.world.peds {
            st.push(p.instance(self.world.time));
        }
        let ped_count = st.len() as u32 - ped_base;

        let pickup_base = st.len() as u32;
        for p in &self.world.pickups {
            st.push(p.instance(self.world.time));
        }
        let pickup_count = st.len() as u32 - pickup_base;

        let inst_bytes = crate::mesh::instances_bytes(st);
        self.queue.write_buffer(&self.instance_buf, 0, inst_bytes);

        // UI.
        let ui = crate::ui::build_hud(&self.world, w as f32, h as f32, self.fps);
        let (ui_vb_bytes, ui_ib_bytes) = ui_bytes(&ui);
        self.queue.write_buffer(&self.ui_vb, 0, ui_vb_bytes);
        self.queue.write_buffer(&self.ui_ib, 0, ui_ib_bytes);
        let ui_index_count = ui.idx.len() as u32;

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });

        let clear = wgpu::Color {
            r: sky.horizon.x as f64,
            g: sky.horizon.y as f64,
            b: sky.horizon.z as f64,
            a: 1.0,
        };
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("scene pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(clear),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });

            pass.set_pipeline(&self.sky_pipeline);
            pass.set_bind_group(0, &self.scene_bg, &[]);
            pass.draw(0..3, 0..1);

            pass.set_pipeline(&self.scene_pipeline);
            pass.set_bind_group(0, &self.scene_bg, &[]);

            let range = |base: u32, count: u32| -> std::ops::Range<wgpu::BufferAddress> {
                (base as u64 * INSTANCE_SIZE)..((base + count.max(0)) as u64 * INSTANCE_SIZE)
            };

            // Static city: 1 identity instance.
            pass.set_vertex_buffer(0, self.city_mesh.vb.slice(..));
            pass.set_vertex_buffer(1, self.instance_buf.slice(range(0, 1)));
            pass.set_index_buffer(self.city_mesh.ib.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..self.city_mesh.index_count, 0, 0..1);

            if car_count > 0 {
                pass.set_vertex_buffer(0, self.car_mesh.vb.slice(..));
                pass.set_vertex_buffer(1, self.instance_buf.slice(range(car_base, car_count)));
                pass.set_index_buffer(self.car_mesh.ib.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..self.car_mesh.index_count, 0, 0..car_count);
            }

            if ped_count > 0 {
                pass.set_vertex_buffer(0, self.ped_mesh.vb.slice(..));
                pass.set_vertex_buffer(1, self.instance_buf.slice(range(ped_base, ped_count)));
                pass.set_index_buffer(self.ped_mesh.ib.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..self.ped_mesh.index_count, 0, 0..ped_count);
            }

            if pickup_count > 0 {
                pass.set_vertex_buffer(0, self.pickup_mesh.vb.slice(..));
                pass.set_vertex_buffer(1, self.instance_buf.slice(range(pickup_base, pickup_count)));
                pass.set_index_buffer(self.pickup_mesh.ib.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..self.pickup_mesh.index_count, 0, 0..pickup_count);
            }
        }

        if ui_index_count > 0 {
            let mut ui_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("ui pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            ui_pass.set_pipeline(&self.ui_pipeline);
            ui_pass.set_bind_group(0, &self.ui_bg, &[]);
            let vb_len = ui_vb_bytes.len() as u64;
            let ib_len = ui_ib_bytes.len() as u64;
            ui_pass.set_vertex_buffer(0, self.ui_vb.slice(0..vb_len));
            ui_pass.set_index_buffer(self.ui_ib.slice(0..ib_len), wgpu::IndexFormat::Uint32);
            ui_pass.draw_indexed(0..ui_index_count, 0, 0..1);
        }

        self.queue.submit(Some(encoder.finish()));
        frame.present();
    }

    pub fn window(&self) -> &Arc<Window> {
        &self.window
    }
}

fn create_depth(device: &wgpu::Device, w: u32, h: u32) -> wgpu::TextureView {
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("depth"),
        size: wgpu::Extent3d {
            width: w.max(1),
            height: h.max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth24Plus,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    tex.create_view(&wgpu::TextureViewDescriptor::default())
}

fn to_columns(m: crate::math::Mat4) -> [[f32; 4]; 4] {
    [
        [m.c[0], m.c[1], m.c[2], m.c[3]],
        [m.c[4], m.c[5], m.c[6], m.c[7]],
        [m.c[8], m.c[9], m.c[10], m.c[11]],
        [m.c[12], m.c[13], m.c[14], m.c[15]],
    ]
}

fn struct_bytes<T>(v: &T) -> &[u8] {
    unsafe { std::slice::from_raw_parts(v as *const T as *const u8, std::mem::size_of::<T>()) }
}
