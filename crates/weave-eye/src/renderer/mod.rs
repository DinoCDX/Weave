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

mod batch;
mod draw;
mod instances;
mod layouts;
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

#[allow(dead_code)]
pub(crate) struct GpuLod {
    pub(crate) vertices: wgpu::Buffer,
    pub(crate) indices: wgpu::Buffer,
    pub(crate) index_count: u32,
    pub(crate) clusters: wgpu::Buffer,
    pub(crate) cluster_count: u32,
}

pub(crate) struct GpuMesh {
    pub(crate) lods: Vec<GpuLod>,
    pub(crate) radius: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct BatchDraw {
    pub(crate) mesh: usize,
    pub(crate) first: u32,
    pub(crate) count: u32,
}

pub(crate) struct Hzb {
    pub(crate) _texture: wgpu::Texture,
    pub(crate) all: wgpu::TextureView,
    pub(crate) levels: u32,
    pub(crate) dims: Vec<(u32, u32)>,
    pub(crate) l0: wgpu::BindGroup,
    pub(crate) down: Vec<wgpu::BindGroup>,
}

pub(crate) struct DrawResources {
    pub(crate) shadow_pipeline: wgpu::RenderPipeline,
    pub(crate) shadow_bind_group: wgpu::BindGroup,
    pub(crate) shadow_uniform: wgpu::Buffer,
    pub(crate) shadow_view: wgpu::TextureView,
    pub(crate) shadow_sampler: wgpu::Sampler,
    pub(crate) shadows_enabled: bool,
    pub(crate) ambient_occlusion_enabled: bool,
    pub(crate) ao_raw: wgpu::TextureView,
    pub(crate) ao_blur: wgpu::TextureView,
    pub(crate) ao_sampler: wgpu::Sampler,
    pub(crate) ao_layout: wgpu::BindGroupLayout,
    pub(crate) ao_blur_layout: wgpu::BindGroupLayout,
    pub(crate) ao_pipeline: wgpu::RenderPipeline,
    pub(crate) ao_blur_pipeline: wgpu::RenderPipeline,
    pub(crate) ao_bind: Option<wgpu::BindGroup>,
    pub(crate) ao_blur_bind: Option<wgpu::BindGroup>,
    pub(crate) ao_valid: bool,
    pub(crate) normal_view: wgpu::TextureView,
    pub(crate) normal_sampler: wgpu::Sampler,
    pub(crate) pipeline: wgpu::RenderPipeline,
    pub(crate) direct: wgpu::RenderPipeline,
    pub(crate) depth_pipeline: wgpu::RenderPipeline,
    pub(crate) use_direct: bool,
    pub(crate) bind_layout: wgpu::BindGroupLayout,
    pub(crate) bind_group: wgpu::BindGroup,
    pub(crate) uniform: wgpu::Buffer,
    pub(crate) lights_store: wgpu::Buffer,
    pub(crate) indices: wgpu::Buffer,
    pub(crate) indices_capacity: usize,
    pub(crate) ranges: wgpu::Buffer,
    pub(crate) meshes: Vec<GpuMesh>,
    pub(crate) batches: Vec<BatchDraw>,
    pub(crate) groups: Vec<u32>,
    pub(crate) cull_layout: wgpu::BindGroupLayout,
    pub(crate) cull_pipeline: wgpu::ComputePipeline,
    pub(crate) hzb_l0_layout: wgpu::BindGroupLayout,
    pub(crate) hzb_down_layout: wgpu::BindGroupLayout,
    pub(crate) hzb_l0_pipeline: wgpu::ComputePipeline,
    pub(crate) hzb_down_pipeline: wgpu::ComputePipeline,
    pub(crate) hzb: Hzb,
    pub(crate) camera_ubo: wgpu::Buffer,
    pub(crate) raw_instances: wgpu::Buffer,
    pub(crate) flags: wgpu::Buffer,
    pub(crate) camera_compact: wgpu::Buffer,
    pub(crate) camera_compact2: wgpu::Buffer,
    pub(crate) shadow_compact: wgpu::Buffer,
    pub(crate) capacity: usize,
    pub(crate) slots: Vec<BatchSlot>,
    pub(crate) binds: Vec<[wgpu::BindGroup; 3]>,
    pub(crate) binds_valid: bool,
    pub(crate) build_hzb: bool,
    pub(crate) occlusion_active: bool,
    pub(crate) hzb_ready: bool,
    pub(crate) uploaded: Vec<u8>,
    pub(crate) upload_bytes: usize,
    pub(crate) instances_dirty: bool,
    pub(crate) batch_versions: Vec<Option<u64>>,
    pub(crate) layout_changed: bool,
    pub(crate) shadow_reuse: bool,
    pub(crate) shadow_valid: bool,
    pub(crate) shadow_matrix: [f32; 16],
}

pub struct Renderer {
    pub(crate) gpu_timer: Option<GpuTimer>,
    pub(crate) surface: Option<wgpu::Surface<'static>>,
    pub(crate) output: Option<wgpu::TextureView>,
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
    pub(crate) target: (u32, u32),
    pub(crate) scene: Option<wgpu::TextureView>,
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

#[cfg(test)]
mod versioned_upload_tests {
    use super::versions_unchanged;

    #[test]
    pub(crate) fn a_versioned_scene_is_unchanged_only_when_every_version_matches() {
        assert!(versions_unchanged(
            [Some(1), Some(2)].into_iter(),
            &[Some(1), Some(2)]
        ));
        assert!(!versions_unchanged(
            [Some(1), Some(3)].into_iter(),
            &[Some(1), Some(2)]
        ));
    }

    #[test]
    pub(crate) fn an_unversioned_batch_is_never_treated_as_unchanged() {
        assert!(!versions_unchanged([None].into_iter(), &[None]));
        assert!(!versions_unchanged(
            [Some(1), None].into_iter(),
            &[Some(1), None]
        ));
    }

    #[test]
    pub(crate) fn a_change_in_the_number_of_batches_is_a_change() {
        assert!(!versions_unchanged([Some(1)].into_iter(), &[]));
        assert!(!versions_unchanged([].into_iter(), &[Some(1)]));
        assert!(versions_unchanged([].into_iter(), &[]));
    }
}

pub(crate) fn build_compute(
    device: &wgpu::Device,
    label: &str,
    layout: &wgpu::BindGroupLayout,
    source: &str,
    entry: &str,
) -> wgpu::ComputePipeline {
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some(label),
        bind_group_layouts: &[Some(layout)],
        immediate_size: 0,
    });
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some(label),
        source: wgpu::ShaderSource::Wgsl(source.into()),
    });
    device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some(label),
        layout: Some(&pipeline_layout),
        module: &module,
        entry_point: Some(entry),
        compilation_options: Default::default(),
        cache: None,
    })
}

pub(crate) fn create_hzb(
    device: &wgpu::Device,
    width: u32,
    height: u32,
    depth: &wgpu::TextureView,
    l0_layout: &wgpu::BindGroupLayout,
    down_layout: &wgpu::BindGroupLayout,
) -> Hzb {
    let width = width.max(1);
    let height = height.max(1);
    let levels = 32 - width.max(height).leading_zeros();
    let mut dims = Vec::with_capacity(levels as usize);
    let (mut w, mut h) = (width, height);
    for _ in 0..levels {
        dims.push((w, h));
        w = w.div_ceil(2);
        h = h.div_ceil(2);
    }
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("hzb"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: levels,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::R32Float,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::STORAGE_BINDING,
        view_formats: &[],
    });
    let level_view = |mip: u32| {
        texture.create_view(&wgpu::TextureViewDescriptor {
            base_mip_level: mip,
            mip_level_count: Some(1),
            ..Default::default()
        })
    };
    let all = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let l0 = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("hzb level 0"),
        layout: l0_layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(depth),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(&level_view(0)),
            },
        ],
    });
    let down = (1..levels)
        .map(|mip| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("hzb down"),
                layout: down_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&level_view(mip - 1)),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(&level_view(mip)),
                    },
                ],
            })
        })
        .collect();
    Hzb {
        _texture: texture,
        all,
        levels,
        dims,
        l0,
        down,
    }
}

pub(crate) fn build_cull_pipeline(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
) -> wgpu::ComputePipeline {
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("cull"),
        bind_group_layouts: &[Some(layout)],
        immediate_size: 0,
    });
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("cull"),
        source: wgpu::ShaderSource::Wgsl(CULL_SOURCE.into()),
    });
    device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("cull"),
        layout: Some(&pipeline_layout),
        module: &module,
        entry_point: Some("cull_main"),
        compilation_options: Default::default(),
        cache: None,
    })
}

pub(crate) struct CullBinding<'a> {
    pub(crate) params: &'a wgpu::Buffer,
    pub(crate) raw: &'a wgpu::Buffer,
    pub(crate) out: &'a wgpu::Buffer,
    pub(crate) args: &'a wgpu::Buffer,
    pub(crate) flags: &'a wgpu::Buffer,
    pub(crate) camera: &'a wgpu::Buffer,
    pub(crate) hzb: &'a wgpu::TextureView,
}

pub(crate) fn make_cull_bind(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    binding: &CullBinding<'_>,
) -> wgpu::BindGroup {
    let entries = [
        wgpu::BindGroupEntry {
            binding: 0,
            resource: binding.params.as_entire_binding(),
        },
        wgpu::BindGroupEntry {
            binding: 1,
            resource: binding.raw.as_entire_binding(),
        },
        wgpu::BindGroupEntry {
            binding: 2,
            resource: binding.out.as_entire_binding(),
        },
        wgpu::BindGroupEntry {
            binding: 3,
            resource: binding.args.as_entire_binding(),
        },
        wgpu::BindGroupEntry {
            binding: 4,
            resource: binding.flags.as_entire_binding(),
        },
        wgpu::BindGroupEntry {
            binding: 5,
            resource: binding.camera.as_entire_binding(),
        },
        wgpu::BindGroupEntry {
            binding: 6,
            resource: wgpu::BindingResource::TextureView(binding.hzb),
        },
    ];
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("cull"),
        layout,
        entries: &entries,
    })
}

pub(crate) fn build_depth_pipeline(
    device: &wgpu::Device,
    layout: &wgpu::PipelineLayout,
) -> wgpu::RenderPipeline {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("depth prepass"),
        source: wgpu::ShaderSource::Wgsl(DEPTH_SOURCE.into()),
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("depth prepass"),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[
                Some(wgpu::VertexBufferLayout {
                    array_stride: VERTEX_BYTES,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &VERTEX_ATTRIBUTES,
                }),
                Some(wgpu::VertexBufferLayout {
                    array_stride: INSTANCE_BYTES,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &INSTANCE_ATTRIBUTES,
                }),
            ],
        },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: Some(wgpu::DepthStencilState {
            format: DEPTH_FORMAT,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::Less),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        }),
        multisample: wgpu::MultisampleState::default(),
        fragment: None,
        multiview_mask: None,
        cache: None,
    })
}

pub(crate) fn classify(
    lights: &[Light],
    storage: &mut Vec<Light>,
    directional: &mut [Light; MAX_DIRECTIONAL],
) -> (usize, usize) {
    storage.clear();
    let mut directional_count = 0;
    let mut dropped = 0;
    for light in lights {
        if let Light::Directional { .. } = light {
            if directional_count < MAX_DIRECTIONAL {
                directional[directional_count] = *light;
                directional_count += 1;
            } else {
                dropped += 1;
            }
        } else if storage.len() < MAX_LIGHTS {
            storage.push(*light);
        } else {
            dropped += 1;
        }
    }
    (directional_count, dropped)
}

#[cfg(test)]
pub(crate) fn cull_append(
    out: &mut Vec<DrawInstance>,
    instances: &[DrawInstance],
    view_proj: Mat4,
    mesh_radius: f32,
) {
    let planes = frustum_planes(view_proj);
    for instance in instances {
        let center = instance.model.w_axis.truncate();
        let scale = instance
            .model
            .x_axis
            .truncate()
            .length()
            .max(instance.model.y_axis.truncate().length())
            .max(instance.model.z_axis.truncate().length());
        let radius = mesh_radius * scale;
        let inside = planes
            .iter()
            .all(|plane| plane.truncate().dot(center) + plane.w >= -radius);
        if inside {
            out.push(*instance);
        }
    }
}

pub(crate) fn frustum_planes(view_proj: Mat4) -> [Vec4; 6] {
    let r0 = view_proj.row(0);
    let r1 = view_proj.row(1);
    let r2 = view_proj.row(2);
    let r3 = view_proj.row(3);
    let raw = [r3 + r0, r3 - r0, r3 + r1, r3 - r1, r2, r3 - r2];
    raw.map(|plane| {
        let length = plane.truncate().length();
        if length > 0.0 { plane / length } else { plane }
    })
}

impl DrawResources {
    pub(crate) fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        width: u32,
        height: u32,
        depth: &wgpu::TextureView,
    ) -> (Self, ShaderState) {
        let storage = |binding: u32| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only: true },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let bind_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("frame"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                storage(1),
                storage(2),
                storage(3),
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 5,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 6,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 7,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 8,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2Array,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 9,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("cube"),
            bind_group_layouts: &[Some(&bind_layout)],
            immediate_size: 0,
        });
        let pipeline = build_pipeline(
            device,
            &pipeline_layout,
            format,
            EMBEDDED_CUBE,
            false,
            wgpu::CompareFunction::LessEqual,
        )
        .expect("the embedded cube shader compiles");
        let direct_text =
            direct_source(EMBEDDED_CUBE).expect("the embedded shader has the cluster block");
        let direct = build_pipeline(
            device,
            &pipeline_layout,
            format,
            &direct_text,
            false,
            wgpu::CompareFunction::LessEqual,
        )
        .expect("the direct cube shader compiles");
        let depth_pipeline = build_depth_pipeline(device, &pipeline_layout);
        let cull_layout = cull_bind_layout(device);
        let cull_pipeline = build_cull_pipeline(device, &cull_layout);

        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("frame uniform"),
            size: FRAME_BYTES,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let lights_store = create_storage(device, MAX_LIGHTS as u64 * LIGHT_BYTES, "lights");
        let indices_capacity = 1024;
        let indices = create_storage(device, indices_capacity as u64 * 4, "light indices");
        let ranges = create_storage(device, CLUSTER_COUNT as u64 * 8, "cluster ranges");
        let shadow_view = device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("shadow map"),
                size: wgpu::Extent3d {
                    width: SHADOW_SIZE,
                    height: SHADOW_SIZE,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: DEPTH_FORMAT,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&wgpu::TextureViewDescriptor::default());
        let ao_placeholder = create_ao_texture(device, 1, 1);
        let flat = NormalMap::from_rgba(1, 1, &[128, 128, 255, 255])
            .expect("a 1x1 flat normal map is valid");
        let normal_view = upload_normal_array(device, queue, std::slice::from_ref(&flat));
        let normal_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("normal map"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            address_mode_w: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            lod_min_clamp: 0.0,
            lod_max_clamp: 32.0,
            compare: None,
            anisotropy_clamp: 1,
            border_color: None,
        });
        let ao_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("ao"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            lod_min_clamp: 0.0,
            lod_max_clamp: 0.0,
            compare: None,
            anisotropy_clamp: 1,
            border_color: None,
        });
        let ao_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ao"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
            ],
        });
        let ao_blur_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ao blur"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        let ao_pipeline = build_fullscreen_pipeline(device, &ao_layout, AO_SOURCE, "ao");
        let ao_blur_pipeline =
            build_fullscreen_pipeline(device, &ao_blur_layout, BLUR_SOURCE, "ao blur");
        let shadow_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("shadow compare"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            lod_min_clamp: 0.0,
            lod_max_clamp: 0.0,
            compare: Some(wgpu::CompareFunction::LessEqual),
            anisotropy_clamp: 1,
            border_color: None,
        });
        let bind_group = make_bind_group(
            device,
            &bind_layout,
            &uniform,
            &lights_store,
            &indices,
            &ranges,
            &shadow_view,
            &shadow_sampler,
            &ao_placeholder,
            &ao_sampler,
            &normal_view,
            &normal_sampler,
        );

        let shadow_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("shadow"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let shadow_uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("shadow uniform"),
            size: 64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let shadow_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("shadow"),
            layout: &shadow_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: shadow_uniform.as_entire_binding(),
            }],
        });
        let shadow_pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("shadow"),
                bind_group_layouts: &[Some(&shadow_layout)],
                immediate_size: 0,
            });
        let shadow_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("shadow"),
            source: wgpu::ShaderSource::Wgsl(include_str!("../../shaders/shadow.wgsl").into()),
        });
        let shadow_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("shadow"),
            layout: Some(&shadow_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shadow_module,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[
                    Some(wgpu::VertexBufferLayout {
                        array_stride: VERTEX_BYTES,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &VERTEX_ATTRIBUTES,
                    }),
                    Some(wgpu::VertexBufferLayout {
                        array_stride: INSTANCE_BYTES,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &INSTANCE_ATTRIBUTES,
                    }),
                ],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState {
                    constant: 2,
                    slope_scale: 2.0,
                    clamp: 0.0,
                },
            }),
            multisample: wgpu::MultisampleState::default(),
            fragment: None,
            multiview_mask: None,
            cache: None,
        });

        let cube_mesh = upload_mesh(device, &[cube()]);

        let hzb_l0_layout = hzb_layout(device, "hzb level 0", true);
        let hzb_down_layout = hzb_layout(device, "hzb down", false);
        let hzb_l0_pipeline = build_compute(
            device,
            "hzb level 0",
            &hzb_l0_layout,
            HZB_L0_SOURCE,
            "hzb_l0",
        );
        let hzb_down_pipeline = build_compute(
            device,
            "hzb down",
            &hzb_down_layout,
            HZB_DOWN_SOURCE,
            "hzb_down",
        );
        let hzb = create_hzb(
            device,
            width,
            height,
            depth,
            &hzb_l0_layout,
            &hzb_down_layout,
        );
        let camera_ubo = create_uniform(device, CAMERA_BYTES, "camera occlusion");
        let instance_capacity = 64;
        let mut shader = ShaderState::new(pipeline_layout, format);
        shader.remember(shader.active, pipeline.clone());
        let draws = Self {
            shadow_pipeline,
            shadow_bind_group,
            shadow_uniform,
            shadow_view,
            shadow_sampler,
            shadows_enabled: false,
            ambient_occlusion_enabled: true,
            ao_raw: ao_placeholder.clone(),
            ao_blur: ao_placeholder.clone(),
            ao_sampler,
            ao_layout,
            ao_blur_layout,
            ao_pipeline,
            ao_blur_pipeline,
            ao_bind: None,
            ao_blur_bind: None,
            ao_valid: false,
            normal_view,
            normal_sampler,
            pipeline,
            direct,
            depth_pipeline,
            use_direct: false,
            bind_layout,
            bind_group,
            uniform,
            lights_store,
            indices,
            indices_capacity,
            ranges,
            meshes: vec![cube_mesh],
            batches: Vec::new(),
            groups: Vec::new(),
            cull_layout,
            cull_pipeline,
            hzb_l0_layout,
            hzb_down_layout,
            hzb_l0_pipeline,
            hzb_down_pipeline,
            hzb,
            camera_ubo,
            raw_instances: create_instance_buffer(device, instance_capacity),
            flags: create_storage(device, instance_capacity as u64 * 4, "flags"),
            camera_compact: create_compact_buffer(device, instance_capacity * MAX_LODS),
            camera_compact2: create_compact_buffer(device, instance_capacity * MAX_LODS),
            shadow_compact: create_compact_buffer(device, instance_capacity * MAX_LODS),
            capacity: instance_capacity,
            slots: Vec::new(),
            binds: Vec::new(),
            binds_valid: false,
            build_hzb: false,
            occlusion_active: false,
            hzb_ready: false,
            uploaded: Vec::new(),
            upload_bytes: 0,
            instances_dirty: false,
            batch_versions: Vec::new(),
            layout_changed: true,
            shadow_reuse: false,
            shadow_valid: false,
            shadow_matrix: [0.0; 16],
        };
        (draws, shader)
    }
}

pub(crate) fn create_storage(
    device: &wgpu::Device,
    size: u64,
    label: &'static str,
) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn make_bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    uniform: &wgpu::Buffer,
    lights: &wgpu::Buffer,
    indices: &wgpu::Buffer,
    ranges: &wgpu::Buffer,
    shadow_view: &wgpu::TextureView,
    shadow_sampler: &wgpu::Sampler,
    ao_view: &wgpu::TextureView,
    ao_sampler: &wgpu::Sampler,
    normal_view: &wgpu::TextureView,
    normal_sampler: &wgpu::Sampler,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("frame"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: lights.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: indices.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: ranges.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 4,
                resource: wgpu::BindingResource::TextureView(shadow_view),
            },
            wgpu::BindGroupEntry {
                binding: 5,
                resource: wgpu::BindingResource::Sampler(shadow_sampler),
            },
            wgpu::BindGroupEntry {
                binding: 6,
                resource: wgpu::BindingResource::TextureView(ao_view),
            },
            wgpu::BindGroupEntry {
                binding: 7,
                resource: wgpu::BindingResource::Sampler(ao_sampler),
            },
            wgpu::BindGroupEntry {
                binding: 8,
                resource: wgpu::BindingResource::TextureView(normal_view),
            },
            wgpu::BindGroupEntry {
                binding: 9,
                resource: wgpu::BindingResource::Sampler(normal_sampler),
            },
        ],
    })
}

pub(crate) const VERTEX_ATTRIBUTES: [wgpu::VertexAttribute; 3] = [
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
        format: wgpu::VertexFormat::Float32,
        offset: 24,
        shader_location: 2,
    },
];

pub(crate) const INSTANCE_ATTRIBUTES: [wgpu::VertexAttribute; 5] = [
    wgpu::VertexAttribute {
        format: wgpu::VertexFormat::Float32x4,
        offset: 0,
        shader_location: 3,
    },
    wgpu::VertexAttribute {
        format: wgpu::VertexFormat::Float32x4,
        offset: 16,
        shader_location: 4,
    },
    wgpu::VertexAttribute {
        format: wgpu::VertexFormat::Float32x4,
        offset: 32,
        shader_location: 5,
    },
    wgpu::VertexAttribute {
        format: wgpu::VertexFormat::Unorm8x4,
        offset: 48,
        shader_location: 7,
    },
    wgpu::VertexAttribute {
        format: wgpu::VertexFormat::Unorm8x4,
        offset: 52,
        shader_location: 8,
    },
];

pub(crate) fn build_pipeline(
    device: &wgpu::Device,
    layout: &wgpu::PipelineLayout,
    format: wgpu::TextureFormat,
    source: &str,
    depth_write: bool,
    depth_compare: wgpu::CompareFunction,
) -> Result<wgpu::RenderPipeline, String> {
    let guard = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("cube"),
        source: wgpu::ShaderSource::Wgsl(source.into()),
    });
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("cube"),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[
                Some(wgpu::VertexBufferLayout {
                    array_stride: VERTEX_BYTES,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &VERTEX_ATTRIBUTES,
                }),
                Some(wgpu::VertexBufferLayout {
                    array_stride: INSTANCE_BYTES,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &INSTANCE_ATTRIBUTES,
                }),
            ],
        },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: Some(wgpu::DepthStencilState {
            format: DEPTH_FORMAT,
            depth_write_enabled: Some(depth_write),
            depth_compare: Some(depth_compare),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        }),
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs_main"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    });
    match pollster::block_on(guard.pop()) {
        Some(error) => Err(error.to_string()),
        None => Ok(pipeline),
    }
}

pub(crate) fn key_shadow_matrix(direction: Vec3) -> Mat4 {
    let direction = direction.normalize_or_zero();
    let up = if direction.y.abs() > 0.99 {
        Vec3::Z
    } else {
        Vec3::Y
    };
    let eye = -direction * SHADOW_DISTANCE;
    let view = view::look_at_mat4(eye, Vec3::ZERO, up);
    let projection = directx::orthographic(
        -SHADOW_HALF_EXTENT,
        SHADOW_HALF_EXTENT,
        -SHADOW_HALF_EXTENT,
        SHADOW_HALF_EXTENT,
        SHADOW_NEAR,
        SHADOW_FAR,
    );
    projection * view
}

pub(crate) fn shadow_view_proj_bytes(matrix: Mat4) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(64);
    push_floats(&mut bytes, &matrix.to_cols_array());
    bytes
}

pub(crate) fn upload_mesh(device: &wgpu::Device, lods: &[Mesh]) -> GpuMesh {
    let uploaded = lods.iter().map(|mesh| upload_lod(device, mesh)).collect();
    GpuMesh {
        lods: uploaded,
        radius: lods[0].bounding_radius,
    }
}

pub(crate) fn upload_lod(device: &wgpu::Device, mesh: &Mesh) -> GpuLod {
    let mut vertex_bytes = Vec::with_capacity(mesh.vertices.len() * 28);
    for vertex in &mesh.vertices {
        push_floats(&mut vertex_bytes, &vertex.position);
        push_floats(&mut vertex_bytes, &vertex.normal);
        push_floats(&mut vertex_bytes, &[vertex.ao]);
    }
    let mut index_bytes = Vec::with_capacity(mesh.indices.len() * 4);
    for index in &mesh.indices {
        index_bytes.extend_from_slice(&index.to_le_bytes());
    }
    let vertices = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("mesh vertices"),
        contents: &vertex_bytes,
        usage: wgpu::BufferUsages::VERTEX,
    });
    let indices = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("mesh indices"),
        contents: &index_bytes,
        usage: wgpu::BufferUsages::INDEX,
    });
    let clusters_list = crate::meshlet::build_clusters(mesh, crate::meshlet::CLUSTER_TRIANGLES);
    let clusters = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("mesh clusters"),
        contents: &crate::meshlet::cluster_bytes(&clusters_list),
        usage: wgpu::BufferUsages::STORAGE,
    });
    GpuLod {
        vertices,
        indices,
        index_count: u32::try_from(mesh.indices.len()).unwrap_or(u32::MAX),
        clusters,
        cluster_count: u32::try_from(clusters_list.len()).unwrap_or(u32::MAX),
    }
}

pub(crate) fn create_instance_buffer(device: &wgpu::Device, capacity: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("instances"),
        size: capacity as u64 * INSTANCE_BYTES,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

pub(crate) fn create_compact_buffer(device: &wgpu::Device, capacity: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("compacted instances"),
        size: capacity as u64 * INSTANCE_BYTES,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::STORAGE,
        mapped_at_creation: false,
    })
}

pub(crate) fn create_uniform(
    device: &wgpu::Device,
    size: u64,
    label: &'static str,
) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

pub(crate) fn create_args(device: &wgpu::Device) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("indirect args"),
        size: SLOT_ARGS_BYTES,
        usage: wgpu::BufferUsages::STORAGE
            | wgpu::BufferUsages::INDIRECT
            | wgpu::BufferUsages::COPY_SRC
            | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

pub(crate) fn upload_normal_array(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    maps: &[NormalMap],
) -> wgpu::TextureView {
    let first = &maps[0];
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("normal maps"),
        size: wgpu::Extent3d {
            width: first.width,
            height: first.height,
            depth_or_array_layers: maps.len() as u32,
        },
        mip_level_count: first.levels.len() as u32,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    for (layer, map) in maps.iter().enumerate() {
        let (mut width, mut height) = (map.width, map.height);
        for (level, data) in map.levels.iter().enumerate() {
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &texture,
                    mip_level: level as u32,
                    origin: wgpu::Origin3d {
                        x: 0,
                        y: 0,
                        z: layer as u32,
                    },
                    aspect: wgpu::TextureAspect::All,
                },
                data,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(width * 4),
                    rows_per_image: Some(height),
                },
                wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
            );
            width = (width / 2).max(1);
            height = (height / 2).max(1);
        }
    }
    texture.create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(wgpu::TextureViewDimension::D2Array),
        ..Default::default()
    })
}

pub(crate) fn ao_size(target: (u32, u32)) -> (u32, u32) {
    ((target.0 / 2).max(1), (target.1 / 2).max(1))
}

pub(crate) fn create_ao_texture(
    device: &wgpu::Device,
    width: u32,
    height: u32,
) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("ambient occlusion"),
            size: wgpu::Extent3d {
                width: width.max(1),
                height: height.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&wgpu::TextureViewDescriptor::default())
}

pub(crate) fn build_fullscreen_pipeline(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    source: &str,
    label: &str,
) -> wgpu::RenderPipeline {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some(label),
        source: wgpu::ShaderSource::Wgsl(source.into()),
    });
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some(label),
        bind_group_layouts: &[Some(layout)],
        immediate_size: 0,
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(label),
        layout: Some(&pipeline_layout),
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fs_main"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format: wgpu::TextureFormat::R8Unorm,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    })
}

pub(crate) const AO_SOURCE: &str = concat!(
    include_str!("../../shaders/frame.wgsl"),
    include_str!("../../shaders/ao.wgsl")
);

pub(crate) const BLUR_SOURCE: &str = concat!(
    include_str!("../../shaders/frame.wgsl"),
    include_str!("../../shaders/blur.wgsl")
);

pub(crate) fn output_texture(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    width: u32,
    height: u32,
) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("offscreen output"),
            size: wgpu::Extent3d {
                width: width.max(1),
                height: height.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        })
        .create_view(&wgpu::TextureViewDescriptor::default())
}

pub(crate) fn create_depth(device: &wgpu::Device, width: u32, height: u32) -> wgpu::TextureView {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("depth"),
        size: wgpu::Extent3d {
            width: width.max(1),
            height: height.max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: DEPTH_FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    texture.create_view(&wgpu::TextureViewDescriptor::default())
}

pub(crate) fn push_floats(out: &mut Vec<u8>, values: &[f32]) {
    for value in values {
        out.extend_from_slice(&value.to_le_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;

    pub(crate) fn instance_at(translation: Vec3, scale: f32) -> DrawInstance {
        DrawInstance::new(
            Mat4::from_scale_rotation_translation(
                Vec3::splat(scale),
                glam::Quat::IDENTITY,
                translation,
            ),
            [1.0; 4],
        )
    }

    pub(crate) fn cull_into(
        out: &mut Vec<DrawInstance>,
        instances: &[DrawInstance],
        view_proj: Mat4,
    ) {
        out.clear();
        cull_append(out, instances, view_proj, 0.866_025_4);
    }

    pub(crate) fn camera_matrix() -> Mat4 {
        crate::camera::Camera::default().view_proj(16.0 / 9.0)
    }

    #[test]
    pub(crate) fn a_cube_at_the_target_is_kept_and_one_behind_the_camera_is_dropped() {
        let instances = [
            instance_at(Vec3::ZERO, 1.0),
            instance_at(Vec3::new(0.0, 0.0, 50.0), 1.0),
        ];
        let mut out = Vec::new();
        cull_into(&mut out, &instances, camera_matrix());
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].model.w_axis.truncate(), Vec3::ZERO);
    }

    #[test]
    pub(crate) fn a_cube_far_to_the_side_is_dropped() {
        let instances = [instance_at(Vec3::new(500.0, 0.0, 0.0), 1.0)];
        let mut out = Vec::new();
        cull_into(&mut out, &instances, camera_matrix());
        assert!(out.is_empty());
    }

    #[test]
    pub(crate) fn a_cube_straddling_the_edge_of_the_view_is_kept() {
        let camera = crate::camera::Camera::default();
        let aspect = 16.0 / 9.0;
        let half_width_at_origin_distance = (camera.fov_y_radians / 2.0).tan() * aspect;
        let distance = camera.eye.length();
        let edge_x = half_width_at_origin_distance * distance;
        let instances = [instance_at(Vec3::new(edge_x, 0.0, 0.0), 2.0)];
        let mut out = Vec::new();
        cull_into(&mut out, &instances, camera.view_proj(aspect));
        assert_eq!(out.len(), 1, "a sphere crossing the frustum edge is kept");
    }

    #[test]
    pub(crate) fn the_output_buffer_is_reused_between_frames() {
        let instances = [instance_at(Vec3::ZERO, 1.0); 4];
        let mut out = Vec::with_capacity(16);
        cull_into(&mut out, &instances, camera_matrix());
        let capacity = out.capacity();
        cull_into(&mut out, &instances, camera_matrix());
        assert_eq!(out.capacity(), capacity);
    }

    #[test]
    pub(crate) fn the_light_limits_split_directional_from_storage_and_count_drops() {
        let sun = Light::default();
        let point = Light::accent(Vec3::ZERO, Vec3::ONE, 1.0, 1.0);
        let mut directional = [Light::default(); MAX_DIRECTIONAL];
        let mut storage = Vec::new();
        let (count, dropped) = classify(&[sun, point, point], &mut storage, &mut directional);
        assert_eq!((count, dropped), (1, 0));
        assert_eq!(storage.len(), 2);

        let suns = vec![sun; MAX_DIRECTIONAL + 2];
        let (count, dropped) = classify(&suns, &mut storage, &mut directional);
        assert_eq!((count, dropped), (MAX_DIRECTIONAL, 2));

        let points = vec![point; MAX_LIGHTS + 3];
        let (_, dropped) = classify(&points, &mut storage, &mut directional);
        assert_eq!(storage.len(), MAX_LIGHTS);
        assert_eq!(dropped, 3);
    }

    #[test]
    pub(crate) fn the_frame_uniform_holds_the_matrix_header_and_every_light_slot() {
        assert_eq!(
            FRAME_BYTES,
            (16 + 16 + 4 + 4 + 4 + 16 + 4 + MAX_DIRECTIONAL as u64 * 16 + 16 + 16 + 4 + 4 + 4 + 4)
                * 4
        );
    }

    #[test]
    pub(crate) fn content_hash_is_stable_and_changes_with_the_text() {
        assert_eq!(content_hash("abc"), content_hash("abc"));
        assert_ne!(content_hash("abc"), content_hash("abd"));
        assert_eq!(content_hash(EMBEDDED_CUBE), content_hash(EMBEDDED_CUBE));
    }

    #[test]
    pub(crate) fn a_caster_outside_the_camera_still_casts_when_the_light_reaches_it() {
        let light = key_shadow_matrix(Vec3::Y);
        let caster = [instance_at(Vec3::new(0.0, 30.0, 0.0), 1.0)];
        let mut from_camera = Vec::new();
        cull_append(&mut from_camera, &caster, camera_matrix(), 0.866_025_4);
        assert!(from_camera.is_empty());
        let mut from_light = Vec::new();
        cull_append(&mut from_light, &caster, light, 0.866_025_4);
        assert_eq!(from_light.len(), 1);
    }

    #[test]
    pub(crate) fn the_gpu_records_match_their_shader_layouts() {
        let instance = instance_at(Vec3::ZERO, 1.0);
        let mut bytes = Vec::new();
        push_instance(&mut bytes, &instance);
        assert_eq!(bytes.len() as u64, INSTANCE_BYTES);
        assert_eq!(
            cull_params_bytes([[0.0; 4]; 6], 0, 0, 1, 0, 1, 1.0, 0.0).len() as u64,
            CULL_PARAM_BYTES
        );
        assert_eq!(
            camera_bytes(Mat4::IDENTITY, Mat4::IDENTITY, [1.0; 4], [1.0; 4]).len() as u64,
            CAMERA_BYTES
        );
        assert_eq!(
            lod_args_bytes([36u32].into_iter()).len() as u64,
            ARGS_BYTES * MAX_LODS as u64
        );
    }
}

#[cfg(test)]
mod upload_tests {
    use super::*;

    pub(crate) fn record(value: u8) -> Vec<u8> {
        vec![value; INSTANCE_BYTES as usize]
    }

    pub(crate) fn join(records: &[Vec<u8>]) -> Vec<u8> {
        records.concat()
    }

    #[test]
    pub(crate) fn identical_instances_upload_nothing() {
        let bytes = join(&[record(1), record(2), record(3)]);
        assert!(dirty_runs(&bytes, &bytes).is_empty());
    }

    #[test]
    pub(crate) fn one_changed_instance_is_one_run() {
        let before = join(&[record(1), record(2), record(3)]);
        let after = join(&[record(1), record(9), record(3)]);
        let stride = INSTANCE_BYTES as usize;
        assert_eq!(dirty_runs(&after, &before), vec![stride..2 * stride]);
    }

    #[test]
    pub(crate) fn adjacent_changes_merge_and_separate_ones_split() {
        let stride = INSTANCE_BYTES as usize;
        let before = join(&[record(1), record(2), record(3), record(4)]);
        let after = join(&[record(9), record(9), record(3), record(9)]);
        assert_eq!(
            dirty_runs(&after, &before),
            vec![0..2 * stride, 3 * stride..4 * stride]
        );
    }

    #[test]
    pub(crate) fn a_change_in_the_last_instance_closes_the_run() {
        let stride = INSTANCE_BYTES as usize;
        let before = join(&[record(1), record(2)]);
        let after = join(&[record(1), record(9)]);
        assert_eq!(dirty_runs(&after, &before), vec![stride..2 * stride]);
    }

    #[test]
    pub(crate) fn packed_records_match_the_gpu_layout() {
        let instance = DrawInstance::new(
            Mat4::from_translation(Vec3::new(1.0, 2.0, 3.0)),
            [1.0, 0.0, 0.5, 2.0],
        )
        .with_material(0.25, 1.0);
        let mut bytes = Vec::new();
        push_instance(&mut bytes, &instance);
        assert_eq!(bytes.len() as u64, INSTANCE_BYTES);
        let floats: Vec<f32> = bytes[..48]
            .chunks(4)
            .map(|chunk| f32::from_le_bytes(chunk.try_into().unwrap()))
            .collect();
        assert_eq!(floats[3], 1.0);
        assert_eq!(floats[7], 2.0);
        assert_eq!(floats[11], 3.0);
        assert_eq!(&bytes[48..52], &[255, 0, 128, 255]);
        assert_eq!(&bytes[52..54], &[64, 255]);
    }
}

#[cfg(test)]
mod batch_tests {
    use super::*;
    use glam::Vec3;

    #[test]
    pub(crate) fn a_bigger_mesh_is_culled_by_its_own_radius() {
        let camera = crate::camera::Camera::default();
        let view_proj = camera.view_proj(16.0 / 9.0);
        let edge = Vec3::new(3.0, 0.0, 0.0);
        let at_edge = [DrawInstance::new(Mat4::from_translation(edge), [1.0; 4])];
        let mut small = Vec::new();
        cull_append(&mut small, &at_edge, view_proj, 0.5);
        let mut large = Vec::new();
        cull_append(&mut large, &at_edge, view_proj, 3.0);
        assert!(
            large.len() >= small.len(),
            "a larger bounding radius keeps at least as much"
        );
        assert_eq!(large.len(), 1, "a large mesh reaching into view is kept");
    }
}

#[cfg(test)]
mod shadow_tests {
    use super::*;
    use glam::Vec3;

    #[test]
    pub(crate) fn the_key_shadow_frustum_is_centred_on_the_scene_and_keeps_depth_in_range() {
        let direction = Vec3::new(-0.5, -1.0, -0.4).normalize();
        let matrix = key_shadow_matrix(direction);
        let clip = matrix * Vec4::new(0.0, 0.0, 0.0, 1.0);
        let ndc = clip.truncate() / clip.w;
        assert!(
            ndc.x.abs() < 1e-5 && ndc.y.abs() < 1e-5,
            "origin is centred: {ndc:?}"
        );
        assert!((0.0..=1.0).contains(&ndc.z), "depth is in range: {ndc:?}");
    }

    #[test]
    pub(crate) fn a_point_on_the_ground_near_the_scene_is_inside_the_shadow_frustum() {
        let matrix = key_shadow_matrix(Vec3::NEG_Y);
        let clip = matrix * Vec4::new(10.0, -1.4, 10.0, 1.0);
        let ndc = clip.truncate() / clip.w;
        assert!(
            ndc.x.abs() <= 1.0 && ndc.y.abs() <= 1.0,
            "ground point is covered: {ndc:?}"
        );
    }

    #[test]
    pub(crate) fn the_frame_uniform_matches_the_shader_layout() {
        assert_eq!(
            FRAME_BYTES,
            (16 + 16 + 4 + 4 + 4 + 16 + 4 + MAX_DIRECTIONAL as u64 * 16 + 16 + 16 + 4 + 4 + 4 + 4)
                * 4
        );
    }
}

#[cfg(test)]
mod hd_shader_tests {
    use super::*;

    #[test]
    pub(crate) fn the_lit_and_ao_shaders_declare_the_same_frame_layout() {
        let frame = include_str!("../../shaders/frame.wgsl");
        assert!(include_str!("../../shaders/cube.wgsl").contains(frame));
        assert!(AO_SOURCE.contains(frame));
    }
}

#[cfg(test)]
mod normal_layer_tests {
    use super::*;

    #[test]
    pub(crate) fn every_layer_index_survives_the_gpu_packing() {
        for layer in 0..MAX_NORMAL_LAYERS {
            let instance = DrawInstance::new(Mat4::IDENTITY, [1.0; 4])
                .with_normal_strength(1.0)
                .with_normal_layer(layer);
            let mut bytes = Vec::new();
            push_instance(&mut bytes, &instance);
            assert_eq!(bytes.len(), 64);
            let packed = bytes[52..56].to_vec();
            assert_eq!(packed[0], 0, "metallic is zero");
            assert_eq!(packed[3], layer as u8, "layer {layer} survives packing");
        }
    }
}
