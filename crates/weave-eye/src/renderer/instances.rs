use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawInstance {
    pub model: Mat4,
    pub color: [f32; 4],
    pub material: [f32; 4],
}

impl DrawInstance {
    pub fn new(model: Mat4, color: [f32; 4]) -> Self {
        Self {
            model,
            color,
            material: DEFAULT_MATERIAL,
        }
    }

    pub fn with_normal_strength(mut self, strength: f32) -> Self {
        self.material[2] = strength;
        self
    }

    pub fn with_normal_layer(mut self, layer: usize) -> Self {
        self.material[3] = layer.min(255) as f32 / 255.0;
        self
    }

    pub fn with_material(mut self, metallic: f32, roughness: f32) -> Self {
        self.material[0] = metallic;
        self.material[1] = roughness;
        self
    }
}

pub(crate) fn push_instance(out: &mut Vec<u8>, instance: &DrawInstance) {
    let m = instance.model.to_cols_array();
    push_floats(
        out,
        &[
            m[0], m[1], m[2], m[12], m[4], m[5], m[6], m[13], m[8], m[9], m[10], m[14],
        ],
    );
    out.extend_from_slice(&pack_unorm8(instance.color));
    out.extend_from_slice(&pack_unorm8([
        instance.material[0],
        instance.material[1],
        instance.material[2],
        instance.material[3],
    ]));
    out.extend_from_slice(&[0u8; 8]);
}

pub(crate) fn pack_unorm8(values: [f32; 4]) -> [u8; 4] {
    values.map(|value| (value.clamp(0.0, 1.0) * 255.0).round() as u8)
}

pub(crate) fn dirty_runs(bytes: &[u8], uploaded: &[u8]) -> Vec<std::ops::Range<usize>> {
    let stride = INSTANCE_BYTES as usize;
    let count = bytes.len() / stride;
    let mut runs = Vec::new();
    let mut start: Option<usize> = None;
    for index in 0..=count {
        let differs = index < count && {
            let range = index * stride..(index + 1) * stride;
            bytes[range.clone()] != uploaded[range]
        };
        match (differs, start) {
            (true, None) => start = Some(index),
            (false, Some(first)) => {
                runs.push(first * stride..index * stride);
                start = None;
            }
            _ => {}
        }
    }
    runs
}

pub(crate) fn sync_instances(
    queue: &wgpu::Queue,
    buffer: &wgpu::Buffer,
    uploaded: &mut Vec<u8>,
    bytes: &[u8],
) -> (usize, bool) {
    if uploaded.len() != bytes.len() {
        uploaded.clear();
        uploaded.extend_from_slice(bytes);
        if !bytes.is_empty() {
            queue.write_buffer(buffer, 0, bytes);
        }
        return (bytes.len(), !bytes.is_empty());
    }
    let mut written = 0;
    for range in dirty_runs(bytes, uploaded) {
        queue.write_buffer(buffer, range.start as u64, &bytes[range.clone()]);
        uploaded[range.clone()].copy_from_slice(&bytes[range.clone()]);
        written += range.len();
    }
    (written, written > 0)
}
