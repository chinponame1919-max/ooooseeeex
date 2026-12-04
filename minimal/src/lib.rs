fn main() {}

use jni::objects::{JObject, JValue};

fn toast(msg: &str) {
    let _ = std::panic::catch_unwind(|| -> Result<(), Box<dyn std::error::Error>> {
        let ctx = ndk_context::android_context();
        let vm = unsafe { jni::JavaVM::from_raw(ctx.vm().cast())? };
        let mut env = vm.attach_current_thread()?;
        let activity = unsafe { JObject::from_raw(ctx.context().cast()) };
        let text: String = msg.chars().take(400).collect();
        let s = env.new_string(&text)?;
        let toast = env
            .call_static_method(
                "android/widget/Toast",
                "makeText",
                "(Landroid/content/Context;Ljava/lang/CharSequence;I)Landroid/widget/Toast;",
                &[JValue::Object(&activity), JValue::Object(&s), JValue::from(1)],
            )?
            .l()?;
        env.call_method(&toast, "show", "()V", &[])?;
        Ok(())
    });
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(_app: android_activity::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("gtacitymin"),
    );
    std::panic::set_hook(Box::new(|info| {
        toast(&format!("CRASH: {}", info));
    }));
    log::info!("minimal test starting");

    toast("T1/3 native OK");

    let res: Result<String, String> = pollster::block_on(async {
        let inst = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::VULKAN | wgpu::Backends::GL,
            ..Default::default()
        });
        let adapter = inst
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::LowPower,
                compatible_surface: None,
                force_fallback_adapter: false,
            })
            .await
            .map_err(|e| format!("no adapter: {}", e))?;
        let info = adapter.get_info();
        let (dev, _queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: None,
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::downlevel_defaults(),
                memory_hints: wgpu::MemoryHints::default(),
                trace: wgpu::Trace::Off,
            })
            .await
            .map_err(|e| format!("no device: {}", e))?;

        let tex = dev.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: 64,
                height: 64,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
        let mut enc = dev.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        {
            let _pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 1.0,
                            g: 0.0,
                            b: 0.0,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
        }
        let result = dev.poll(wgpu::PollType::Wait);
        match result {
            Ok(_) => Ok(format!("GPU OK: {} {:?}", info.name, info.backend)),
            Err(e) => Err(format!("poll failed: {:?}", e)),
        }
    });

    match res {
        Ok(m) => toast(&format!("T2/3 {}", m)),
        Err(e) => toast(&format!("T2/3 GPU FAIL: {}", e)),
    }
    toast("T3/3 test done");
    std::thread::sleep(std::time::Duration::from_secs(12));
}
