use bytemuck::{Pod, Zeroable};
use wgpu::Device;
use wgpu::wgt::BufferDescriptor;
use wgpu::{Buffer, BufferUsages};

#[repr(C)]
#[derive(Debug, Copy, Clone, Pod, Zeroable)]
pub struct Circle {
    position: [f32; 2],
    old_position: [f32;2],
    radius: f32,
    color: u32,
    _padding: [u32;2],
}

impl Circle {
    pub fn create_buffer(device: &Device, num_circles: u32) -> Buffer {
        device.create_buffer(&BufferDescriptor {
            label: Some("Circle Buffer"),
            size: (size_of::<Circle>() as u32 * num_circles).into(),
            usage: BufferUsages::STORAGE,
            mapped_at_creation: false,
        })
    }
}
