use super::*;

pub(crate) fn shadow_pixels_per_unit() -> f32 {
    SHADOW_SIZE as f32 * 0.5 / SHADOW_HALF_EXTENT
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn cull_params_bytes(
    planes: [[f32; 4]; 6],
    first: u32,
    count: u32,
    lod_count: u32,
    phase: u32,
    capacity: u32,
    radius: f32,
    shadow_scale: f32,
) -> Vec<u8> {
    let mut out = Vec::with_capacity(CULL_PARAM_BYTES as usize);
    for plane in planes {
        push_floats(&mut out, &plane);
    }
    for value in [first, count, lod_count, phase, capacity] {
        out.extend_from_slice(&value.to_le_bytes());
    }
    out.extend_from_slice(&radius.to_le_bytes());
    out.extend_from_slice(&[0u8; 4]);
    out.extend_from_slice(&shadow_scale.to_le_bytes());
    out
}

pub(crate) fn camera_bytes(
    view: Mat4,
    projection: Mat4,
    screen: [f32; 4],
    lods: [f32; 4],
) -> Vec<u8> {
    let mut out = Vec::with_capacity(CAMERA_BYTES as usize);
    push_floats(&mut out, &view.to_cols_array());
    push_floats(&mut out, &projection.to_cols_array());
    push_floats(&mut out, &screen);
    push_floats(&mut out, &lods);
    out
}

pub(crate) fn lod_args_bytes(index_counts: impl Iterator<Item = u32>) -> Vec<u8> {
    let mut out = Vec::with_capacity(SLOT_ARGS_BYTES as usize);
    let mut counts = index_counts;
    for _ in 0..MAX_LODS {
        let index_count = counts.next().unwrap_or(0);
        for value in [index_count, 0, 0, 0, 0] {
            out.extend_from_slice(&value.to_le_bytes());
        }
    }
    out
}

pub(crate) fn cull_bind_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    let buffer = |binding: u32, ty: wgpu::BufferBindingType| wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::COMPUTE,
        ty: wgpu::BindingType::Buffer {
            ty,
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    };
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("cull"),
        entries: &[
            buffer(0, wgpu::BufferBindingType::Uniform),
            buffer(1, wgpu::BufferBindingType::Storage { read_only: true }),
            buffer(2, wgpu::BufferBindingType::Storage { read_only: false }),
            buffer(3, wgpu::BufferBindingType::Storage { read_only: false }),
            buffer(4, wgpu::BufferBindingType::Storage { read_only: false }),
            buffer(5, wgpu::BufferBindingType::Uniform),
            wgpu::BindGroupLayoutEntry {
                binding: 6,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: false },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            },
        ],
    })
}

pub(crate) fn hzb_layout(device: &wgpu::Device, label: &str, depth: bool) -> wgpu::BindGroupLayout {
    let sample_type = if depth {
        wgpu::TextureSampleType::Depth
    } else {
        wgpu::TextureSampleType::Float { filterable: false }
    };
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some(label),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Texture {
                    sample_type,
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::StorageTexture {
                    access: wgpu::StorageTextureAccess::WriteOnly,
                    format: wgpu::TextureFormat::R32Float,
                    view_dimension: wgpu::TextureViewDimension::D2,
                },
                count: None,
            },
        ],
    })
}
