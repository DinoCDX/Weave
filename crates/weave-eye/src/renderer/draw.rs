use super::*;

impl Renderer {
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
        push_floats(
            &mut self.scratch,
            &[self.normal_tiling, self.fog_density, 0.0, 0.0],
        );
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
        self.post_stage.write(&self.queue, self.target);
        {
            let mut cx = PassContext {
                encoder: &mut encoder,
                color: self.scene.as_ref().unwrap_or(&view),
                depth: &self.depth,
                post: self.post.as_ref().unwrap_or(&view),
                post_stage: &self.post_stage,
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
}
