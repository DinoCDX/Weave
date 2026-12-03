use super::*;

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
