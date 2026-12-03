use super::*;

impl Renderer {
    pub fn new(
        target: impl Into<wgpu::SurfaceTarget<'static>>,
        width: u32,
        height: u32,
        backend: Backend,
    ) -> Result<Self, RenderError> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: backend.wgpu_backends(),
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        });
        let surface = instance
            .create_surface(target)
            .map_err(|error| RenderError::Surface(error.to_string()))?;
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            force_fallback_adapter: false,
            compatible_surface: Some(&surface),
            apply_limit_buckets: false,
        }))
        .map_err(|error| RenderError::NoAdapter(error.to_string()))?;
        let timestamps_supported = adapter.features().contains(wgpu::Features::TIMESTAMP_QUERY);
        let descriptor = wgpu::DeviceDescriptor {
            required_features: if timestamps_supported {
                wgpu::Features::TIMESTAMP_QUERY
            } else {
                wgpu::Features::empty()
            },
            ..wgpu::DeviceDescriptor::default()
        };
        let (device, queue) = pollster::block_on(adapter.request_device(&descriptor))
            .map_err(|error| RenderError::Device(error.to_string()))?;
        let config = surface
            .get_default_config(&adapter, width.max(1), height.max(1))
            .ok_or(RenderError::SurfaceUnsupported)?;
        surface.configure(&device, &config);

        let graph = RenderGraph::new(default_passes())
            .map_err(|error| RenderError::Graph(error.to_string()))?;
        Ok(Self::assemble(
            device,
            queue,
            Some(surface),
            config,
            timestamps_supported,
            graph,
        ))
    }

    pub fn new_offscreen(
        device: wgpu::Device,
        queue: wgpu::Queue,
        format: wgpu::TextureFormat,
        width: u32,
        height: u32,
    ) -> Result<Self, RenderError> {
        let timestamps_supported = device.features().contains(wgpu::Features::TIMESTAMP_QUERY);
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
            format,
            width: width.max(1),
            height: height.max(1),
            present_mode: wgpu::PresentMode::Fifo,
            desired_maximum_frame_latency: 2,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: vec![],
            color_space: wgpu::SurfaceColorSpace::Srgb,
        };
        let graph = RenderGraph::new(default_passes())
            .map_err(|error| RenderError::Graph(error.to_string()))?;
        Ok(Self::assemble(
            device,
            queue,
            None,
            config,
            timestamps_supported,
            graph,
        ))
    }

    pub fn output_view(&self) -> Option<&wgpu::TextureView> {
        self.output.as_ref()
    }

    pub(crate) fn assemble(
        device: wgpu::Device,
        queue: wgpu::Queue,
        surface: Option<wgpu::Surface<'static>>,
        config: wgpu::SurfaceConfiguration,
        timestamps_supported: bool,
        graph: RenderGraph,
    ) -> Self {
        let upscaler = Upscaler::new(&device, config.format);
        let depth = create_depth(&device, config.width, config.height);
        let (draws, shader) = DrawResources::new(
            &device,
            &queue,
            config.format,
            config.width,
            config.height,
            &depth,
        );
        let post_stage = PostStage::new(&device, config.format);
        let gpu_timer =
            timestamps_supported.then(|| GpuTimer::new(&device, &queue, graph.slot_count()));

        let (output_image, output) = match surface.is_none() {
            true => {
                let (image, view) =
                    output_target(&device, config.format, config.width, config.height);
                (Some(image), Some(view))
            }
            false => (None, None),
        };
        Self {
            gpu_timer,
            surface,
            device,
            queue,
            config,
            depth,
            graph,
            draws,
            shader,
            scratch: Vec::new(),
            culling: false,
            occlusion: true,
            storage_lights: Vec::new(),
            clusters: ClusterData::default(),
            light_path: LightPath::Auto,
            shadows: true,
            ambient_occlusion: true,
            baked_lighting: true,
            environment_reflections: true,
            normal_tiling: NORMAL_TILING,
            fog_density: 0.0,
            target: (0, 0),
            scene: None,
            upscaler,
            dynres: None,
            scale: 1.0,
            last_frame: None,
            frame_index: 0,
            scale_changed_at: 0,
            output,
            output_image,
            post: None,
            post_stage,
        }
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.config.width = width;
        self.config.height = height;
        if let Some(surface) = self.surface.as_ref() {
            surface.configure(&self.device, &self.config);
        } else {
            let (image, view) = output_target(&self.device, self.config.format, width, height);
            self.output = Some(view);
            self.output_image = Some(image);
        }
        self.target = (0, 0);
        self.ensure_targets();
    }

    pub fn set_dynamic_resolution(&mut self, config: Option<DynamicResolution>) {
        self.scale = config.map_or(1.0, |controller| controller.scale());
        self.dynres = config;
        self.last_frame = None;
    }

    pub fn render_scale(&self) -> f32 {
        self.scale
    }

    pub(crate) fn ensure_targets(&mut self) {
        let size = internal_size(self.config.width, self.config.height, self.scale);
        if size == self.target {
            return;
        }
        self.target = size;
        self.depth = create_depth(&self.device, size.0, size.1);
        let ao_dims = ao_size(size);
        self.draws.ao_raw = create_ao_texture(&self.device, ao_dims.0, ao_dims.1);
        self.draws.ao_blur = create_ao_texture(&self.device, ao_dims.0, ao_dims.1);
        self.draws.ao_valid = false;
        self.draws.hzb = create_hzb(
            &self.device,
            size.0,
            size.1,
            &self.depth,
            &self.draws.hzb_l0_layout,
            &self.draws.hzb_down_layout,
        );
        self.draws.hzb_ready = false;
        self.draws.binds_valid = false;
        let scene = create_scene(&self.device, self.config.format, size);
        let post = create_scene(&self.device, self.config.format, size);
        self.post_stage.rebind(&self.device, &scene);
        self.scene = Some(scene);
        let bind = self.upscaler.make_bind(&self.device, &post);
        self.post = Some(post);
        self.upscaler.bind = Some(bind);
    }

    pub(crate) fn rebuild_ao_binds(&mut self) {
        self.draws.ao_bind = Some(self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ao"),
            layout: &self.draws.ao_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.draws.uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&self.depth),
                },
            ],
        }));
        self.draws.ao_blur_bind = Some(self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ao blur"),
            layout: &self.draws.ao_blur_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&self.draws.ao_raw),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&self.depth),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: self.draws.uniform.as_entire_binding(),
                },
            ],
        }));
        self.draws.bind_group = make_bind_group(
            &self.device,
            &self.draws.bind_layout,
            &self.draws.uniform,
            &self.draws.lights_store,
            &self.draws.indices,
            &self.draws.ranges,
            &self.draws.shadow_view,
            &self.draws.shadow_sampler,
            &self.draws.ao_blur,
            &self.draws.ao_sampler,
            &self.draws.normal_view,
            &self.draws.normal_sampler,
        );
        self.draws.ao_valid = true;
    }
}
