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
        let gpu_timer =
            timestamps_supported.then(|| GpuTimer::new(&device, &queue, graph.slot_count()));

        let output = surface
            .is_none()
            .then(|| output_texture(&device, config.format, config.width, config.height));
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
            target: (0, 0),
            scene: None,
            upscaler,
            dynres: None,
            scale: 1.0,
            last_frame: None,
            frame_index: 0,
            scale_changed_at: 0,
            output,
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
            self.output = Some(output_texture(
                &self.device,
                self.config.format,
                width,
                height,
            ));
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
        self.scene = (size != (self.config.width, self.config.height))
            .then(|| create_scene(&self.device, self.config.format, size));
        let bind = self
            .scene
            .as_ref()
            .map(|view| self.upscaler.make_bind(&self.device, view));
        self.upscaler.bind = bind;
    }

    pub fn visible_counts(&self) -> Vec<u32> {
        let count = self.draws.batches.len();
        if count == 0 {
            return Vec::new();
        }
        let words = 2 * MAX_LODS;
        let staging = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("visible counts"),
            size: (count * words * 4) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("visible counts"),
            });
        for (index, slot) in self.draws.slots.iter().take(count).enumerate() {
            for (phase, args) in slot.args.iter().enumerate() {
                for lod in 0..MAX_LODS {
                    let word = index * words + phase * MAX_LODS + lod;
                    encoder.copy_buffer_to_buffer(
                        args,
                        lod as u64 * ARGS_BYTES + 4,
                        &staging,
                        word as u64 * 4,
                        4,
                    );
                }
            }
        }
        self.queue.submit(Some(encoder.finish()));
        let (sender, receiver) = std::sync::mpsc::channel();
        staging
            .slice(..)
            .map_async(wgpu::MapMode::Read, move |result| {
                let _ = sender.send(result);
            });
        self.wait_idle();
        if !matches!(receiver.recv(), Ok(Ok(()))) {
            return Vec::new();
        }
        let counts: Vec<u32> = {
            let Ok(data) = staging.slice(..).get_mapped_range() else {
                staging.unmap();
                return Vec::new();
            };
            data.chunks_exact(words * 4)
                .map(|batch| {
                    batch
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .map(|chunk| u32::from_le_bytes(*chunk))
                        .sum()
                })
                .collect()
        };
        staging.unmap();
        counts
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

    pub fn set_normal_maps(&mut self, maps: &[NormalMap]) -> Result<(), TextureError> {
        if maps.is_empty() || maps.len() > MAX_NORMAL_LAYERS {
            return Err(TextureError::Decode(format!(
                "between 1 and {MAX_NORMAL_LAYERS} normal maps are supported, got {}",
                maps.len()
            )));
        }
        let (width, height) = (maps[0].width, maps[0].height);
        let resized: Vec<NormalMap> = maps
            .iter()
            .map(|map| map.resampled(width, height))
            .collect::<Result<_, _>>()?;
        self.draws.normal_view = upload_normal_array(&self.device, &self.queue, &resized);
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
        Ok(())
    }

    pub fn set_normal_map(&mut self, map: &NormalMap) -> Result<(), TextureError> {
        self.set_normal_maps(std::slice::from_ref(map))
    }

    pub fn set_normal_tiling(&mut self, tiling: f32) {
        self.normal_tiling = tiling;
    }

    pub fn set_environment_reflections(&mut self, enabled: bool) {
        self.environment_reflections = enabled;
    }

    pub fn set_baked_lighting(&mut self, enabled: bool) {
        self.baked_lighting = enabled;
    }

    pub fn set_ambient_occlusion(&mut self, enabled: bool) {
        self.ambient_occlusion = enabled;
    }

    pub fn set_shadows(&mut self, enabled: bool) {
        self.shadows = enabled;
        self.draws.shadow_valid = false;
    }

    pub fn set_light_path(&mut self, path: LightPath) {
        self.light_path = path;
    }

    pub fn set_culling(&mut self, enabled: bool) {
        self.culling = enabled;
    }

    pub fn set_occlusion_culling(&mut self, enabled: bool) {
        self.occlusion = enabled;
    }

    pub fn use_shader_file(&mut self, path: impl AsRef<Path>) -> Result<ShaderUpdate, ShaderError> {
        let path = path.as_ref().to_path_buf();
        let stamp = shader::modified_time(&path)?;
        let text = shader::read_text(&path)?;
        self.shader.path = Some(path);
        self.shader.stamp = Some(stamp);
        self.install_shader(&text)
    }

    pub fn reload_shader(&mut self) -> Result<ShaderUpdate, ShaderError> {
        let Some(path) = self.shader.path.clone() else {
            return Ok(ShaderUpdate::Unchanged);
        };
        let stamp = shader::modified_time(&path)?;
        if self.shader.stamp == Some(stamp) {
            return Ok(ShaderUpdate::Unchanged);
        }
        self.shader.stamp = Some(stamp);
        let text = shader::read_text(&path)?;
        self.install_shader(&text)
    }

    pub fn shader_error(&self) -> Option<&str> {
        self.shader.last_error.as_deref()
    }

    pub(crate) fn install_shader(&mut self, text: &str) -> Result<ShaderUpdate, ShaderError> {
        let hash = content_hash(text);
        if hash == self.shader.active {
            return Ok(ShaderUpdate::Unchanged);
        }
        let direct_text = match direct_source(text) {
            Ok(direct_text) => direct_text,
            Err(message) => {
                self.shader.last_error = Some(message.clone());
                return Err(ShaderError::Compile(message));
            }
        };
        let direct = match build_pipeline(
            &self.device,
            &self.shader.layout,
            self.shader.format,
            &direct_text,
            false,
            wgpu::CompareFunction::LessEqual,
        ) {
            Ok(direct) => direct,
            Err(message) => {
                self.shader.last_error = Some(message.clone());
                return Err(ShaderError::Compile(message));
            }
        };
        if let Some(pipeline) = self.shader.lookup(hash) {
            self.draws.pipeline = pipeline;
            self.draws.direct = direct;
            self.shader.active = hash;
            self.shader.last_error = None;
            return Ok(ShaderUpdate::FromCache);
        }
        match build_pipeline(
            &self.device,
            &self.shader.layout,
            self.shader.format,
            text,
            false,
            wgpu::CompareFunction::LessEqual,
        ) {
            Ok(pipeline) => {
                self.shader.remember(hash, pipeline.clone());
                self.draws.pipeline = pipeline;
                self.draws.direct = direct;
                self.shader.active = hash;
                self.shader.last_error = None;
                Ok(ShaderUpdate::Compiled)
            }
            Err(message) => {
                self.shader.last_error = Some(message.clone());
                Err(ShaderError::Compile(message))
            }
        }
    }

    pub fn draw(
        &mut self,
        camera: &Camera,
        lights: &[Light],
        params: &FrameParams,
        batches: &[Batch<'_>],
    ) -> Result<FrameStats, RenderError> {
        let now = Instant::now();
        let previous = self.last_frame.replace(now);
        let gpu_frame = self.graph.take_gpu_frame();
        self.frame_index += 1;
        if let Some(controller) = self.dynres.as_mut() {
            let sample = if self.gpu_timer.is_some() {
                gpu_frame
            } else {
                previous.map(|earlier| now - earlier)
            };
            let settled = self.gpu_timer.is_none()
                || self.frame_index - self.scale_changed_at > crate::gpu_timer::RING as u64 + 1;
            if let Some(frame) = sample.filter(|_| settled) {
                let before = self.scale;
                self.scale = controller.observe(frame);
                if self.scale != before {
                    self.scale_changed_at = self.frame_index;
                }
            }
        }
        self.ensure_targets();
        if !self.draws.ao_valid {
            self.rebuild_ao_binds();
        }
        self.draws.ambient_occlusion_enabled = self.ambient_occlusion;
        let scale_now = self.scale;
        let submitted: usize = batches.iter().map(|batch| batch.instances.len()).sum();
        let total_lights = lights.len().min(MAX_LIGHTS + MAX_DIRECTIONAL);
        let dropped_before_upload = lights.len().saturating_sub(total_lights);
        let stats_for_skip = |cull: Duration| FrameStats {
            submitted,
            cull,
            lights: total_lights,
            lights_dropped: dropped_before_upload,
            upload_bytes: 0,
            shadow_reused: false,
            render_scale: scale_now,
        };
        let (frame, view) = match self.surface.as_ref() {
            Some(surface) => {
                let frame = match surface.get_current_texture() {
                    wgpu::CurrentSurfaceTexture::Success(frame)
                    | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
                    wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                        surface.configure(&self.device, &self.config);
                        return Ok(stats_for_skip(Duration::ZERO));
                    }
                    _ => return Ok(stats_for_skip(Duration::ZERO)),
                };
                let view = frame
                    .texture
                    .create_view(&wgpu::TextureViewDescriptor::default());
                (Some(frame), view)
            }
            None => {
                let view = self.output.clone().ok_or_else(|| {
                    RenderError::Device("the offscreen renderer has no output texture".to_owned())
                })?;
                (None, view)
            }
        };

        let aspect = self.target.0 as f32 / self.target.1 as f32;
        let view_proj = camera.view_proj(aspect);
        let mut directional = [Light::default(); MAX_DIRECTIONAL];
        let (directional_count, light_dropped) =
            classify(lights, &mut self.storage_lights, &mut directional);
        let light_total = directional_count + self.storage_lights.len();
        self.draws.use_direct = match self.light_path {
            LightPath::Auto => self.storage_lights.len() <= DIRECT_LIGHT_LIMIT,
            LightPath::Direct => true,
            LightPath::Clustered => false,
        };
        if !self.draws.use_direct {
            cluster::build(
                Clip {
                    near: camera.near,
                    far: camera.far,
                },
                camera.view(),
                camera.projection(aspect),
                &self.storage_lights,
                &mut self.clusters,
            );
        }

        self.scratch.clear();
        push_floats(&mut self.scratch, &view_proj.to_cols_array());
        push_floats(&mut self.scratch, &camera.view().to_cols_array());
        push_floats(
            &mut self.scratch,
            &[params.exposure, params.ambient, camera.near, camera.far],
        );
        push_floats(
            &mut self.scratch,
            &[TILES_X as f32, TILES_Y as f32, SLICES as f32, 0.0],
        );
        push_floats(
            &mut self.scratch,
            &[
                self.target.0 as f32,
                self.target.1 as f32,
                directional_count as f32,
                self.storage_lights.len() as f32,
            ],
        );
        let shadows_enabled = self.shadows && directional_count > 0;
        let shadow_view_proj = match directional.first() {
            Some(Light::Directional { direction, .. }) if shadows_enabled => {
                key_shadow_matrix(*direction)
            }
            _ => Mat4::IDENTITY,
        };
        self.draws.shadows_enabled = shadows_enabled;
        push_floats(&mut self.scratch, &shadow_view_proj.to_cols_array());
        push_floats(
            &mut self.scratch,
            &[
                SHADOW_BIAS,
                1.0 / SHADOW_SIZE as f32,
                if shadows_enabled { 1.0 } else { 0.0 },
                SHADOW_NORMAL_OFFSET,
            ],
        );
        self.queue.write_buffer(
            &self.draws.shadow_uniform,
            0,
            &shadow_view_proj_bytes(shadow_view_proj),
        );
        for (index, light) in directional.iter().enumerate() {
            if index < directional_count {
                push_floats(&mut self.scratch, &light.encode());
            } else {
                push_floats(&mut self.scratch, &[0.0; 16]);
            }
        }
        let projection = camera.projection(aspect);
        push_floats(&mut self.scratch, &projection.inverse().to_cols_array());
        push_floats(&mut self.scratch, &projection.to_cols_array());
        push_floats(
            &mut self.scratch,
            &[
                AO_RADIUS,
                AO_BIAS,
                AO_STRENGTH,
                if self.ambient_occlusion { 1.0 } else { 0.0 },
            ],
        );
        push_floats(
            &mut self.scratch,
            &[
                SKY_COLOR[0],
                SKY_COLOR[1],
                SKY_COLOR[2],
                if self.baked_lighting { 1.0 } else { 0.0 },
            ],
        );
        push_floats(
            &mut self.scratch,
            &[
                GROUND_COLOR[0],
                GROUND_COLOR[1],
                GROUND_COLOR[2],
                if self.environment_reflections {
                    1.0
                } else {
                    0.0
                },
            ],
        );
        push_floats(&mut self.scratch, &[self.normal_tiling, 0.0, 0.0, 0.0]);
        self.queue
            .write_buffer(&self.draws.uniform, 0, &self.scratch);
        self.upload_lights();

        let cull_start = Instant::now();
        self.draws.occlusion_active = self.occlusion && self.culling && self.draws.hzb_ready;
        self.draws.build_hzb = self.culling;
        let camera_planes = self.plane_set(view_proj);
        let shadow_planes = shadows_enabled.then(|| self.plane_set(shadow_view_proj));
        let camera_screen = [
            self.target.0 as f32,
            self.target.1 as f32,
            self.draws.hzb.levels as f32,
            if self.draws.occlusion_active {
                1.0
            } else {
                0.0
            },
        ];
        let camera_lods = [LOD_PIXELS[0], LOD_PIXELS[1], LOD_PIXELS[2], camera.near];
        let camera_data = camera_bytes(
            camera.view(),
            camera.projection(aspect),
            camera_screen,
            camera_lods,
        );
        self.queue
            .write_buffer(&self.draws.camera_ubo, 0, &camera_data);
        let shadow_candidate = shadows_enabled
            && self.draws.shadow_valid
            && self.draws.shadow_matrix == shadow_view_proj.to_cols_array();
        self.upload_batches(batches, camera_planes, shadow_planes, shadow_candidate);
        let cull = cull_start.elapsed();

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("frame"),
            });
        let timing_frame = match self.gpu_timer.as_mut() {
            Some(timer) => timer.begin_frame(&self.device, &mut self.graph),
            None => false,
        };
        let timestamps = if timing_frame {
            self.gpu_timer.as_ref().map(GpuTimer::query_set)
        } else {
            None
        };
        {
            let mut cx = PassContext {
                encoder: &mut encoder,
                color: self.scene.as_ref().unwrap_or(&view),
                depth: &self.depth,
                draws: &self.draws,
                timestamps,
                slot: 0,
            };
            self.graph.execute(&mut cx);
        }
        let blit_timed = self.scene.is_some() && timing_frame;
        let blit_index = u32::try_from(self.graph.slot_count() * 2).unwrap_or(0);
        self.upscaler.record(
            &mut encoder,
            &view,
            timestamps
                .filter(|_| blit_timed)
                .map(|set| (set, blit_index)),
        );
        if timing_frame && let Some(timer) = self.gpu_timer.as_mut() {
            timer.finish_frame(&mut encoder, blit_timed);
        }
        self.queue.submit(Some(encoder.finish()));
        if !shadows_enabled {
            self.draws.shadow_valid = false;
        } else if !self.draws.shadow_reuse {
            self.draws.shadow_valid = true;
            self.draws.shadow_matrix = shadow_view_proj.to_cols_array();
        }
        self.draws.hzb_ready = self.culling;
        if timing_frame && let Some(timer) = self.gpu_timer.as_mut() {
            timer.map_after_submit();
        }
        if let Some(frame) = frame {
            self.queue.present(frame);
        }
        Ok(FrameStats {
            submitted,
            cull,
            lights: light_total,
            lights_dropped: light_dropped,
            upload_bytes: self.draws.upload_bytes,
            shadow_reused: self.draws.shadow_reuse,
            render_scale: self.scale,
        })
    }

    pub fn wait_idle(&self) {
        let _ = self.device.poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        });
    }

    pub fn graph_report(&self) -> String {
        self.graph.report()
    }

    pub fn pass_names(&self) -> Vec<&'static str> {
        self.graph.pass_names()
    }

    pub fn pass_timing(&self, name: &str) -> Option<Timing> {
        self.graph.timing(name)
    }

    pub fn gpu_timing(&self, name: &str) -> Option<Timing> {
        self.graph.gpu_timing(name)
    }

    pub fn gpu_timestamps_supported(&self) -> bool {
        self.gpu_timer.is_some()
    }

    pub(crate) fn upload_lights(&mut self) {
        self.scratch.clear();
        for light in &self.storage_lights {
            push_floats(&mut self.scratch, &light.encode());
        }
        if !self.scratch.is_empty() {
            self.queue
                .write_buffer(&self.draws.lights_store, 0, &self.scratch);
        }

        if self.draws.use_direct {
            return;
        }
        self.scratch.clear();
        for range in &self.clusters.ranges {
            self.scratch.extend_from_slice(&range[0].to_le_bytes());
            self.scratch.extend_from_slice(&range[1].to_le_bytes());
        }
        self.queue
            .write_buffer(&self.draws.ranges, 0, &self.scratch);

        let needed = self.clusters.indices.len().max(1);
        if needed > self.draws.indices_capacity {
            let capacity = needed.next_power_of_two();
            self.draws.indices = create_storage(&self.device, capacity as u64 * 4, "light indices");
            self.draws.indices_capacity = capacity;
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
        }
        self.scratch.clear();
        for index in &self.clusters.indices {
            self.scratch.extend_from_slice(&index.to_le_bytes());
        }
        if !self.scratch.is_empty() {
            self.queue
                .write_buffer(&self.draws.indices, 0, &self.scratch);
        }
    }

    pub(crate) fn plane_set(&self, view_proj: Mat4) -> [[f32; 4]; 6] {
        if self.culling {
            frustum_planes(view_proj).map(|plane| plane.to_array())
        } else {
            PASS_ALL
        }
    }

    pub(crate) fn upload_batches(
        &mut self,
        batches: &[Batch<'_>],
        camera: [[f32; 4]; 6],
        shadow: Option<[[f32; 4]; 6]>,
        shadow_candidate: bool,
    ) {
        let total: usize = batches.iter().map(|batch| batch.instances.len()).sum();
        let previous_batches = std::mem::take(&mut self.draws.batches);
        self.draws.groups.clear();
        let mut first = 0usize;
        for batch in batches {
            let count = u32::try_from(batch.instances.len()).unwrap_or(u32::MAX);
            self.draws.batches.push(BatchDraw {
                mesh: batch.mesh.0,
                first: u32::try_from(first).unwrap_or(u32::MAX),
                count,
            });
            self.draws.groups.push(count.div_ceil(WORKGROUP_SIZE));
            first += batch.instances.len();
        }
        self.draws.layout_changed = previous_batches != self.draws.batches;
        let reallocated = total > self.draws.capacity;
        if reallocated {
            self.draws.capacity = total.max(1).next_power_of_two();
            self.draws.raw_instances = create_instance_buffer(&self.device, self.draws.capacity);
            self.draws.camera_compact =
                create_compact_buffer(&self.device, self.draws.capacity * MAX_LODS);
            self.draws.camera_compact2 =
                create_compact_buffer(&self.device, self.draws.capacity * MAX_LODS);
            self.draws.shadow_compact =
                create_compact_buffer(&self.device, self.draws.capacity * MAX_LODS);
            self.draws.flags =
                create_storage(&self.device, self.draws.capacity as u64 * 4, "flags");
            self.draws.binds_valid = false;
            self.draws.uploaded.clear();
        }
        let unchanged_versions = versions_unchanged(
            batches.iter().map(|batch| batch.version),
            &self.draws.batch_versions,
        );
        self.draws.batch_versions.clear();
        self.draws
            .batch_versions
            .extend(batches.iter().map(|batch| batch.version));
        let static_scene = unchanged_versions && !self.draws.layout_changed && !reallocated;
        let (upload_bytes, instances_dirty) = if static_scene {
            (0, false)
        } else {
            self.scratch.clear();
            for batch in batches {
                for instance in batch.instances {
                    push_instance(&mut self.scratch, instance);
                }
            }
            sync_instances(
                &self.queue,
                &self.draws.raw_instances,
                &mut self.draws.uploaded,
                &self.scratch,
            )
        };
        self.draws.upload_bytes = upload_bytes;
        self.draws.instances_dirty = instances_dirty;
        let reuse =
            shadow_candidate && !instances_dirty && !self.draws.layout_changed && !reallocated;
        self.draws.shadow_reuse = reuse;
        while self.draws.slots.len() < batches.len() {
            self.draws.slots.push(BatchSlot::new(&self.device));
        }
        let capacity = u32::try_from(self.draws.capacity).unwrap_or(u32::MAX);
        let phase1 = u32::from(self.draws.occlusion_active);
        for (index, batch) in self.draws.batches.iter().enumerate() {
            let slot = &self.draws.slots[index];
            let mesh = &self.draws.meshes[batch.mesh];
            let lod_count = u32::try_from(mesh.lods.len()).unwrap_or(1);
            let radius = mesh.radius;
            let args = lod_args_bytes(mesh.lods.iter().map(|lod| lod.index_count));
            let (first, count) = (batch.first, batch.count);
            self.queue.write_buffer(
                &slot.params[0],
                0,
                &cull_params_bytes(
                    camera, first, count, lod_count, phase1, capacity, radius, 0.0,
                ),
            );
            self.queue.write_buffer(
                &slot.params[1],
                0,
                &cull_params_bytes(camera, first, count, lod_count, 2, capacity, radius, 0.0),
            );
            self.queue.write_buffer(
                &slot.params[2],
                0,
                &cull_params_bytes(
                    shadow.unwrap_or(camera),
                    first,
                    count,
                    lod_count,
                    3,
                    capacity,
                    radius,
                    shadow_pixels_per_unit(),
                ),
            );
            let written = if reuse { 2 } else { 3 };
            for args_buffer in &slot.args[..written] {
                self.queue.write_buffer(args_buffer, 0, &args);
            }
        }
        if !self.draws.binds_valid || self.draws.binds.len() != self.draws.slots.len() {
            self.draws.binds.clear();
            let hzb = &self.draws.hzb.all;
            for slot in &self.draws.slots {
                let phase_one = make_cull_bind(
                    &self.device,
                    &self.draws.cull_layout,
                    &CullBinding {
                        params: &slot.params[0],
                        raw: &self.draws.raw_instances,
                        out: &self.draws.camera_compact,
                        args: &slot.args[0],
                        flags: &self.draws.flags,
                        camera: &self.draws.camera_ubo,
                        hzb,
                    },
                );
                let phase_two = make_cull_bind(
                    &self.device,
                    &self.draws.cull_layout,
                    &CullBinding {
                        params: &slot.params[1],
                        raw: &self.draws.raw_instances,
                        out: &self.draws.camera_compact2,
                        args: &slot.args[1],
                        flags: &self.draws.flags,
                        camera: &self.draws.camera_ubo,
                        hzb,
                    },
                );
                let shadow_bind = make_cull_bind(
                    &self.device,
                    &self.draws.cull_layout,
                    &CullBinding {
                        params: &slot.params[2],
                        raw: &self.draws.raw_instances,
                        out: &self.draws.shadow_compact,
                        args: &slot.args[2],
                        flags: &self.draws.flags,
                        camera: &self.draws.camera_ubo,
                        hzb,
                    },
                );
                self.draws.binds.push([phase_one, phase_two, shadow_bind]);
            }
            self.draws.binds_valid = true;
        }
    }
}
