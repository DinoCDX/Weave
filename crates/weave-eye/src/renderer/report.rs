use super::*;

impl Renderer {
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
}
