use super::*;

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

pub(crate) fn push_floats(out: &mut Vec<u8>, values: &[f32]) {
    for value in values {
        out.extend_from_slice(&value.to_le_bytes());
    }
}
