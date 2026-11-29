use bytemuck::cast_slice;
use glam::Vec2;
use wgpu::util::{BufferInitDescriptor, DeviceExt};
use wgpu::{Buffer, BufferUsages, Color, Device};

pub struct Body {
    pub mass: f32,
    pub position: Vec2,
    pub velocity: Vec2,
    pub acceleration: Vec2,
    pub color: Color,
    pub radius: f32,
}

impl Default for Body {
    fn default() -> Self {
        Self {
            mass: 1.0,
            position: Vec2::ZERO,
            velocity: Vec2::ZERO,
            acceleration: Vec2::ZERO,
            color: Color::WHITE,
            radius: 1.0,
        }
    }
}

pub struct Bodies {
    pub mass_buffer: Buffer,
    pub position_buffer: Buffer,
    pub velocity_buffer: Buffer,
    pub acceleration_buffer: Buffer,
    pub color_buffer: Buffer,
    pub radius_buffer: Buffer,
}

impl Bodies {
    pub fn init_buffers(bodies: &Vec<Body>, device: &Device) -> Self {
        let len = bodies.len();
        let mut mass_vec = Vec::with_capacity(len);
        let mut velocity_vec = Vec::with_capacity(len);
        let mut acceleration_vec = Vec::with_capacity(len);
        let mut position_vec = Vec::with_capacity(len);
        let mut color_vec = Vec::with_capacity(len);
        let mut radius_vec = Vec::with_capacity(len);

        for body in bodies {
            mass_vec.push(body.mass);
            velocity_vec.push(body.velocity);
            acceleration_vec.push(body.acceleration);
            position_vec.push(body.position);
            color_vec.push(color_to_array(body.color));
            radius_vec.push(body.radius);
        }

        let mass_buffer = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Mass Buffer"),
            contents: cast_slice(&mass_vec),
            usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
        });
        let velocity_buffer = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Velocity Buffer"),
            contents: cast_slice(&velocity_vec),
            usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
        });
        let acceleration_buffer = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Acceleration Buffer"),
            contents: cast_slice(&acceleration_vec),
            usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
        });
        let position_buffer = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Position Buffer"),
            contents: cast_slice(&position_vec),
            usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
        });
        let color_buffer = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Color Buffer"),
            contents: cast_slice(&color_vec),
            usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
        });
        let radius_buffer = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Radius Buffer"),
            contents: cast_slice(&radius_vec),
            usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
        });

        Self {
            mass_buffer,
            position_buffer,
            velocity_buffer,
            acceleration_buffer,
            color_buffer,
            radius_buffer,
        }
    }
}

fn color_to_array(c: Color) -> [f32; 4] {
    [c.r as f32, c.g as f32, c.b as f32, c.a as f32]
}
