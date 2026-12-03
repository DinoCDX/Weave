use std::path::Path;

use weave_bench::render_fixture::{
    dense_camera, dense_instances, flat_normal_map, gpu_lights, highlight_camera,
    highlight_instances, highlight_lights, showcase_camera, showcase_instances,
    showcase_normal_map,
};
use weave_eye::{Batch, CUBE, FrameParams, PostOptions, Renderer};

const WIDTH: u32 = 1280;
const HEIGHT: u32 = 720;
const WARMUP: usize = 3;

fn main() {
    let scene = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "showcase".to_owned());
    let Some((device, queue)) = device() else {
        println!("no graphics adapter; nothing rendered");
        return;
    };
    let Ok(mut renderer) = Renderer::new_offscreen(
        device,
        queue,
        wgpu::TextureFormat::Rgba8UnormSrgb,
        WIDTH,
        HEIGHT,
    ) else {
        println!("the offscreen renderer could not be created");
        return;
    };
    let showcase = scene != "dense" && scene != "highlights";
    let highlights = scene == "highlights";
    let (instances, camera, lights) = if highlights {
        (
            highlight_instances(),
            highlight_camera(),
            highlight_lights(),
        )
    } else if showcase {
        (
            showcase_instances(484),
            showcase_camera(),
            gpu_lights(4, true),
        )
    } else {
        (
            dense_instances(10_000),
            dense_camera(),
            gpu_lights(1, false),
        )
    };
    renderer.set_culling(true);
    renderer.set_occlusion_culling(true);
    renderer.set_shadows(showcase);
    renderer.set_ambient_occlusion(showcase);
    renderer.set_environment_reflections(showcase);
    renderer.set_fog(if showcase { 0.004 } else { 0.0 });
    renderer.set_post_options(PostOptions {
        bloom: if highlights {
            0.22
        } else if showcase {
            0.35
        } else {
            0.0
        },
        threshold: if highlights { 0.9 } else { 0.8 },
        radius: 1.0,
        vignette: if showcase { 0.25 } else { 0.0 },
        contrast: if highlights { 1.05 } else { 1.0 },
        saturation: if highlights { 1.1 } else { 1.0 },
    });
    let maps = if showcase {
        showcase_normal_map()
    } else {
        flat_normal_map()
    };
    let Ok(map) = maps else {
        println!("the normal map could not be built");
        return;
    };
    if renderer.set_normal_maps(&[map]).is_err() {
        println!("the normal maps could not be uploaded");
        return;
    }
    let params = FrameParams {
        exposure: if showcase { 0.85 } else { 1.0 },
        ambient: 0.2,
    };
    let batches = [Batch::new(CUBE, &instances)];
    for _ in 0..WARMUP {
        if renderer.draw(&camera, &lights, &params, &batches).is_err() {
            println!("the frame could not be drawn");
            return;
        }
        renderer.wait_idle();
    }
    if renderer.draw(&camera, &lights, &params, &batches).is_err() {
        println!("the frame could not be drawn");
        return;
    }
    renderer.wait_idle();
    let Some(pixels) = renderer.read_output_rgba() else {
        println!("the frame could not be read back");
        return;
    };
    let path = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/media/lookdev"
    ))
    .join(format!("{scene}.png"));
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if image::save_buffer(&path, &pixels, WIDTH, HEIGHT, image::ColorType::Rgba8).is_err() {
        println!("the image could not be written to {}", path.display());
        return;
    }
    let stats = image_stats(&pixels);
    println!(
        "{scene}: {} instances, {} lights, wrote {}",
        instances.len(),
        lights.len(),
        path.display()
    );
    println!(
        "{scene}: mean luma {:.3}, clipped {:.2}% (any channel >= 250), dark {:.2}% (luma < 0.05)",
        stats.0,
        stats.1 * 100.0,
        stats.2 * 100.0
    );
}

fn image_stats(pixels: &[u8]) -> (f32, f32, f32) {
    let count = (pixels.len() / 4) as f32;
    let (mut luma, mut clipped, mut dark) = (0.0f32, 0u32, 0u32);
    for px in pixels.as_chunks::<4>().0 {
        let (r, g, b) = (
            f32::from(px[0]) / 255.0,
            f32::from(px[1]) / 255.0,
            f32::from(px[2]) / 255.0,
        );
        let l = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        luma += l;
        if px[0] >= 250 || px[1] >= 250 || px[2] >= 250 {
            clipped += 1;
        }
        if l < 0.05 {
            dark += 1;
        }
    }
    (luma / count, clipped as f32 / count, dark as f32 / count)
}

fn device() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        force_fallback_adapter: false,
        compatible_surface: None,
        apply_limit_buckets: false,
    }))
    .ok()?;
    pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).ok()
}
