use std::fmt;
use std::path::Path;
use std::time::{Duration, Instant};

use glam::camera::rh::{proj::directx, view};
use glam::{Mat4, Vec3, Vec4};
use wgpu::util::DeviceExt;

use crate::backend::Backend;
use crate::camera::{Camera, FrameParams};
use crate::cluster::{self, CLUSTER_COUNT, Clip, ClusterData, SLICES, TILES_X, TILES_Y};
use crate::dynres::DynamicResolution;
use crate::gpu_timer::GpuTimer;
use crate::graph::{PassContext, RenderGraph, Timing, default_passes};
use crate::lights::{Light, MAX_DIRECTIONAL, MAX_LIGHTS};
use crate::mesh::{Mesh, cube};
use crate::shader::{self, EMBEDDED_CUBE, ShaderError, ShaderState, ShaderUpdate, content_hash};
use crate::textures::{NormalMap, TextureError};

mod culling;
mod pipelines;
mod post;
mod resources;
mod targets;
#[cfg(test)]
mod tests;

pub(crate) use culling::*;
pub(crate) use pipelines::*;
pub use post::PostOptions;
pub(crate) use post::*;
pub(crate) use resources::*;
pub(crate) use targets::*;

mod batch;
mod capture;

mod draw;

mod instances;

mod layouts;

mod report;

mod settings;

mod setup;

mod uploads;

mod upscale;

pub use batch::*;
pub use instances::*;
use layouts::*;
use upscale::*;

pub(crate) const FRAME_BYTES: u64 =
    (16 + 16 + 4 + 4 + 4 + 16 + 4 + MAX_DIRECTIONAL as u64 * 16 + 16 + 16 + 4 + 4 + 4 + 4) * 4;

pub(crate) const NORMAL_TILING: f32 = 0.35;

pub const MAX_NORMAL_LAYERS: usize = 64;

pub(crate) const AO_RADIUS: f32 = 0.9;

pub(crate) const AO_BIAS: f32 = 0.03;

pub(crate) const AO_STRENGTH: f32 = 2.2;

pub(crate) const SKY_COLOR: [f32; 3] = [0.62, 0.70, 0.84];

pub(crate) const GROUND_COLOR: [f32; 3] = [0.30, 0.27, 0.24];

pub(crate) const SHADOW_SIZE: u32 = 2048;

pub(crate) const SHADOW_HALF_EXTENT: f32 = 22.0;

pub(crate) const SHADOW_DISTANCE: f32 = 45.0;

pub(crate) const SHADOW_NEAR: f32 = 5.0;

pub(crate) const SHADOW_FAR: f32 = 100.0;

pub(crate) const SHADOW_BIAS: f32 = 0.0008;

pub(crate) const SHADOW_NORMAL_OFFSET: f32 = 0.04;

pub(crate) const LIGHT_BYTES: u64 = 64;

pub const DIRECT_LIGHT_LIMIT: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LightPath {
    Auto,
    Direct,
    Clustered,
}

pub(crate) const CLUSTER_BLOCK: &str = "    let cluster = cluster_index(input.clip.xy, input.depth);\n    let range = cluster_ranges[cluster];\n    for (var k = 0u; k < range.y; k++) {\n        let light = lights[light_indices[range.x + k]];\n        direct = direct + shade(light, surf);\n    }";

pub(crate) const DIRECT_BLOCK: &str = "    for (var k = 0u; k < u32(frame.viewport.w); k++) {\n        direct = direct + shade(lights[k], surf);\n    }";

pub(crate) fn direct_source(clustered: &str) -> Result<String, String> {
    if !clustered.contains(CLUSTER_BLOCK) {
        return Err("the clustered light loop was not found in the shader".to_owned());
    }
    Ok(clustered.replace(CLUSTER_BLOCK, DIRECT_BLOCK))
}

pub(crate) const VERTEX_BYTES: u64 = 28;

pub(crate) const INSTANCE_BYTES: u64 = 64;

pub(crate) const CULL_PARAM_BYTES: u64 = 128;

pub(crate) const MAX_LODS: usize = 4;

pub(crate) const ARGS_BYTES: u64 = 20;

pub(crate) const SLOT_ARGS_BYTES: u64 = ARGS_BYTES * MAX_LODS as u64;

pub(crate) const CAMERA_BYTES: u64 = 160;

pub(crate) const LOD_PIXELS: [f32; 3] = [200.0, 80.0, 30.0];

pub(crate) const HZB_L0_SOURCE: &str = include_str!("../../shaders/hzb_l0.wgsl");

pub(crate) const HZB_DOWN_SOURCE: &str = include_str!("../../shaders/hzb_down.wgsl");

pub(crate) const WORKGROUP_SIZE: u32 = 64;

pub(crate) const DEFAULT_MATERIAL: [f32; 4] = [0.0, 0.5, 0.0, 0.0];

pub(crate) const PASS_ALL: [[f32; 4]; 6] = [[0.0, 0.0, 0.0, 1.0]; 6];

pub(crate) const CULL_SOURCE: &str = include_str!("../../shaders/cull.wgsl");

pub(crate) const DEPTH_SOURCE: &str = include_str!("../../shaders/depth.wgsl");

pub(crate) const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameStats {
    pub render_scale: f32,
    pub submitted: usize,
    pub cull: Duration,
    pub lights: usize,
    pub lights_dropped: usize,
    pub upload_bytes: usize,
    pub shadow_reused: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RenderError {
    Surface(String),
    NoAdapter(String),
    Device(String),
    SurfaceUnsupported,
    Graph(String),
}

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Surface(text) => write!(f, "could not create the window surface: {text}"),
            Self::NoAdapter(text) => write!(f, "no suitable GPU adapter was found: {text}"),
            Self::Device(text) => write!(f, "could not create a GPU device: {text}"),
            Self::Graph(reason) => write!(f, "the render graph is invalid: {reason}"),
            Self::SurfaceUnsupported => write!(f, "the window surface is not supported by the GPU"),
        }
    }
}

impl std::error::Error for RenderError {}

pub struct Renderer {
    pub(crate) gpu_timer: Option<GpuTimer>,
    pub(crate) surface: Option<wgpu::Surface<'static>>,
    pub(crate) output: Option<wgpu::TextureView>,
    pub(crate) output_image: Option<wgpu::Texture>,
    pub(crate) device: wgpu::Device,
    pub(crate) queue: wgpu::Queue,
    pub(crate) config: wgpu::SurfaceConfiguration,
    pub(crate) depth: wgpu::TextureView,
    pub(crate) graph: RenderGraph,
    pub(crate) draws: DrawResources,
    pub(crate) shader: ShaderState,
    pub(crate) scratch: Vec<u8>,
    pub(crate) culling: bool,
    pub(crate) occlusion: bool,
    pub(crate) storage_lights: Vec<Light>,
    pub(crate) clusters: ClusterData,
    pub(crate) light_path: LightPath,
    pub(crate) shadows: bool,
    pub(crate) ambient_occlusion: bool,
    pub(crate) baked_lighting: bool,
    pub(crate) environment_reflections: bool,
    pub(crate) normal_tiling: f32,
    pub(crate) fog_density: f32,
    pub(crate) target: (u32, u32),
    pub(crate) scene: Option<wgpu::TextureView>,
    pub(crate) post: Option<wgpu::TextureView>,
    pub(crate) post_stage: PostStage,
    pub(crate) upscaler: Upscaler,
    pub(crate) dynres: Option<DynamicResolution>,
    pub(crate) scale: f32,
    pub(crate) last_frame: Option<Instant>,
    pub(crate) frame_index: u64,
    pub(crate) scale_changed_at: u64,
}

pub(crate) fn internal_size(width: u32, height: u32, scale: f32) -> (u32, u32) {
    (
        (width as f32 * scale).round().max(1.0) as u32,
        (height as f32 * scale).round().max(1.0) as u32,
    )
}

pub(crate) fn create_scene(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    size: (u32, u32),
) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("scene color"),
            size: wgpu::Extent3d {
                width: size.0,
                height: size.1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&wgpu::TextureViewDescriptor::default())
}

impl Renderer {
    pub fn add_mesh(&mut self, mesh: &Mesh) -> MeshHandle {
        self.add_mesh_lods(std::slice::from_ref(mesh))
    }

    pub fn add_mesh_lods(&mut self, lods: &[Mesh]) -> MeshHandle {
        assert!(
            !lods.is_empty() && lods.len() <= MAX_LODS,
            "a mesh needs between 1 and {MAX_LODS} levels of detail"
        );
        self.draws.meshes.push(upload_mesh(&self.device, lods));
        MeshHandle(self.draws.meshes.len() - 1)
    }
}

pub(crate) fn versions_unchanged(
    versions: impl ExactSizeIterator<Item = Option<u64>>,
    previous: &[Option<u64>],
) -> bool {
    versions.len() == previous.len()
        && versions
            .zip(previous)
            .all(|(version, last)| version.is_some() && version == *last)
}
