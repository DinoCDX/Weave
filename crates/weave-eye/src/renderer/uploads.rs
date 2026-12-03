use super::*;

impl Renderer {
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
