pub mod city;
pub mod entities;
pub mod font;
pub mod game;
pub mod math;
pub mod mesh;
pub mod render;
pub mod ui;

use winit::application::ApplicationHandler;
use winit::event::{DeviceEvent, ElementState, TouchPhase, WindowEvent};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::Window;

struct App {
    state: Option<render::State>,
}

impl App {
    fn handle_key(&mut self, physical: PhysicalKey, pressed: bool) {
        let Some(state) = self.state.as_mut() else {
            return;
        };
        let input = &mut state.world.input;
        if let PhysicalKey::Code(code) = physical {
            match code {
                KeyCode::KeyW | KeyCode::ArrowUp => input.fwd = pressed,
                KeyCode::KeyS | KeyCode::ArrowDown => input.back = pressed,
                KeyCode::KeyA | KeyCode::ArrowLeft => input.left = pressed,
                KeyCode::KeyD | KeyCode::ArrowRight => input.right = pressed,
                KeyCode::ShiftLeft | KeyCode::ShiftRight => input.sprint = pressed,
                KeyCode::Space => input.handbrake = pressed,
                KeyCode::KeyF | KeyCode::KeyE => {
                    if pressed {
                        input.action = true;
                    }
                }
                _ => {}
            }
        }
    }

    fn handle_touch(&mut self, touch: &winit::event::Touch) {
        let Some(state) = self.state.as_mut() else {
            return;
        };
        let world = &mut state.world;
        world.touch_mode = true;
        match touch.phase {
            TouchPhase::Started => {
                state.touch_state.touch_count += 1;
                state.touch_state.last_pos = Some(touch.location);
                state.touch_state.start_time = Some(std::time::Instant::now());
                state.touch_state.moved = 0.0;
            }
            TouchPhase::Moved => {
                if let Some(last) = state.touch_state.last_pos {
                    let dx = (touch.location.x - last.x) as f32;
                    let dy = (touch.location.y - last.y) as f32;
                    world.input.look_dx += dx * 0.6;
                    world.input.look_dy += dy * 0.6;
                    state.touch_state.moved += (dx * dx + dy * dy).sqrt();
                }
                state.touch_state.last_pos = Some(touch.location);
                world.input.touch_throttle = state.touch_state.touch_count >= 2;
            }
            TouchPhase::Ended | TouchPhase::Cancelled => {
                state.touch_state.touch_count = state.touch_state.touch_count.saturating_sub(1);
                let quick = state
                    .touch_state
                    .start_time
                    .map(|t| t.elapsed().as_millis() < 250)
                    .unwrap_or(false);
                if quick && state.touch_state.moved < 14.0 {
                    world.input.action = true;
                }
                world.input.touch_throttle = state.touch_state.touch_count >= 2;
                state.touch_state.last_pos = None;
            }
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        if self.state.is_none() {
            let attrs = Window::default_attributes()
                .with_title("RUST CITY - wgpu GTA-style")
                .with_inner_size(winit::dpi::LogicalSize::new(1280.0, 720.0));
            match event_loop.create_window(attrs) {
                Ok(window) => match render::State::new(std::sync::Arc::new(window)) {
                    Ok(state) => self.state = Some(state),
                    Err(e) => {
                        let msg = format!("GPU init failed: {}", e);
                        log::error!("{}", msg);
                        eprintln!("{}", msg);
                        #[cfg(target_os = "android")]
                        diagnostics::show_toast(&msg);
                    }
                },
                Err(e) => {
                    eprintln!("failed to create window: {}", e);
                    event_loop.exit();
                }
            }
        }
    }

    fn suspended(&mut self, _event_loop: &winit::event_loop::ActiveEventLoop) {
        self.state = None;
    }

    fn window_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        window_id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        let Some(state) = self.state.as_mut() else {
            return;
        };
        if state.window().id() != window_id {
            return;
        }
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => state.resize(size.width, size.height),
            WindowEvent::RedrawRequested => state.redraw(),
            WindowEvent::KeyboardInput { event, .. } => {
                let pressed = event.state == ElementState::Pressed;
                if pressed && !event.repeat {
                    if let PhysicalKey::Code(KeyCode::Escape) = event.physical_key {
                        state.world.toggle_pause();
                        return;
                    }
                }
                self.handle_key(event.physical_key, pressed);
            }
            WindowEvent::MouseInput { .. } => {}
            WindowEvent::CursorMoved { .. } => {}
            WindowEvent::Touch(touch) => {
                self.handle_touch(&touch);
            }
            _ => {}
        }
    }

    fn device_event(
        &mut self,
        _event_loop: &winit::event_loop::ActiveEventLoop,
        _device_id: winit::event::DeviceId,
        event: DeviceEvent,
    ) {
        if let DeviceEvent::MouseMotion { delta } = event {
            if let Some(state) = self.state.as_mut() {
                state.world.input.look_dx += delta.0 as f32;
                state.world.input.look_dy += delta.1 as f32;
            }
        }
    }

    fn about_to_wait(&mut self, _event_loop: &winit::event_loop::ActiveEventLoop) {
        if let Some(state) = self.state.as_mut() {
            state.window().request_redraw();
        }
    }
}

pub fn run_desktop() {
    let event_loop = winit::event_loop::EventLoop::with_user_event()
        .build()
        .expect("event loop");
    let mut app = App { state: None };
    event_loop.run_app(&mut app).expect("run app");
}

#[cfg(target_os = "android")]
mod diagnostics {
    use jni::objects::{JObject, JValue};

    /// Best-effort on-screen error report so crashes are visible without adb.
    pub fn show_toast(msg: &str) {
        let _ = std::panic::catch_unwind(|| -> Result<(), Box<dyn std::error::Error>> {
            let ctx = ndk_context::android_context();
            let vm = unsafe { jni::JavaVM::from_raw(ctx.vm().cast())? };
            let mut env = vm.attach_current_thread()?;
            let activity = unsafe { JObject::from_raw(ctx.context().cast()) };
            let mut text: String = msg.chars().take(400).collect();
            text = text.replace('{', "").replace('}', "");
            let s = env.new_string(&text)?;
            let toast = env
                .call_static_method(
                    "android/widget/Toast",
                    "makeText",
                    "(Landroid/content/Context;Ljava/lang/CharSequence;I)Landroid/widget/Toast;",
                    &[
                        JValue::Object(&activity),
                        JValue::Object(&s),
                        JValue::from(1),
                    ],
                )?
                .l()?;
            env.call_method(&toast, "show", "()V", &[])?;
            Ok(())
        });
    }
}

#[cfg(target_os = "android")]
pub fn run_android(
    app: winit::platform::android::activity::AndroidApp,
) {
    use winit::platform::android::EventLoopBuilderExtAndroid;
    let event_loop = winit::event_loop::EventLoop::with_user_event()
        .with_android_app(app)
        .build()
        .map_err(|e| {
            let msg = format!("event loop init failed: {}", e);
            diagnostics::show_toast(&msg);
            e
        })
        .expect("event loop");
    let mut app_state = App { state: None };
    let result =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            event_loop.run_app(&mut app_state)
        }));
    if let Err(e) = result {
        let msg = e
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
            .unwrap_or_else(|| "unknown panic".to_string());
        log::error!("event loop panicked: {}", msg);
        diagnostics::show_toast(&format!("CRASH: {}", msg));
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("gtawgucity"),
    );
    std::panic::set_hook(Box::new(|info| {
        let bt = std::backtrace::Backtrace::force_capture();
        let msg = format!("CRASH: {}", info);
        log::error!("PANIC: {}\n{}", info, bt);
        diagnostics::show_toast(&msg);
    }));
    log::info!("starting gtawgucity");
    run_android(app);
    log::info!("event loop ended");
}

#[cfg(test)]
mod shader_tests {
    const SHADERS: &[(&str, &str)] = &[
        ("scene", include_str!("shaders/scene.wgsl")),
        ("sky", include_str!("shaders/sky.wgsl")),
        ("ui", include_str!("shaders/ui.wgsl")),
    ];

    #[test]
    fn wgsl_parses_and_validates() {
        for (name, src) in SHADERS {
            let module = naga::front::wgsl::parse_str(src)
                .unwrap_or_else(|e| panic!("{} failed to parse: {:?}", name, e.message()));
            let mut validator = naga::valid::Validator::new(
                naga::valid::ValidationFlags::all(),
                naga::valid::Capabilities::all(),
            );
            validator
                .validate(&module)
                .unwrap_or_else(|e| panic!("{} failed validation: {:?}", name, e));
        }
    }
}
