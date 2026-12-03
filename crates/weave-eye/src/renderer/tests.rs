use super::*;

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

#[cfg(test)]
mod renderer_checks {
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
