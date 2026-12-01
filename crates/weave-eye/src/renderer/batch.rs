use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MeshHandle(pub(crate) usize);

pub const CUBE: MeshHandle = MeshHandle(0);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Batch<'a> {
    pub mesh: MeshHandle,
    pub instances: &'a [DrawInstance],
    pub version: Option<u64>,
}

impl<'a> Batch<'a> {
    pub fn new(mesh: MeshHandle, instances: &'a [DrawInstance]) -> Self {
        Self {
            mesh,
            instances,
            version: None,
        }
    }

    pub fn versioned(mesh: MeshHandle, instances: &'a [DrawInstance], version: u64) -> Self {
        Self {
            mesh,
            instances,
            version: Some(version),
        }
    }
}

pub(crate) struct BatchSlot {
    pub(crate) params: [wgpu::Buffer; 3],
    pub(crate) args: [wgpu::Buffer; 3],
}

impl BatchSlot {
    pub(crate) fn new(device: &wgpu::Device) -> Self {
        Self {
            params: [
                create_uniform(device, CULL_PARAM_BYTES, "cull params"),
                create_uniform(device, CULL_PARAM_BYTES, "cull params phase 2"),
                create_uniform(device, CULL_PARAM_BYTES, "shadow cull params"),
            ],
            args: [
                create_args(device),
                create_args(device),
                create_args(device),
            ],
        }
    }
}
