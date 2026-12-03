use super::*;

impl Renderer {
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

    pub fn set_fog(&mut self, density: f32) {
        self.fog_density = density.clamp(0.0, 1.0);
    }

    pub fn set_post(&mut self, bloom: f32, vignette: f32) {
        self.post_stage.options.bloom = bloom.clamp(0.0, 2.0);
        self.post_stage.options.vignette = vignette.clamp(0.0, 1.0);
    }

    pub fn set_post_options(&mut self, options: PostOptions) {
        self.post_stage.options = PostOptions {
            bloom: options.bloom.clamp(0.0, 2.0),
            threshold: options.threshold.clamp(0.0, 4.0),
            radius: options.radius.clamp(0.25, 4.0),
            vignette: options.vignette.clamp(0.0, 1.0),
            contrast: options.contrast.clamp(0.5, 2.0),
            saturation: options.saturation.clamp(0.0, 2.0),
        };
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
}
