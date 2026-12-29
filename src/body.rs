use std::f32::consts::PI;
use bytemuck::cast_slice;
use glam::Vec2;
use wgpu::util::{BufferInitDescriptor, DeviceExt};
use wgpu::{Buffer, BufferUsages, Color, Device};
use rand::RngExt;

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
    pub bodies: Vec<Body>
}

impl Bodies {
    pub fn start_data(num_bodies: u32) -> Self {
        let mut start_data = vec![];
        //let r_min = 0.02f32;
        //let r_max = 1.0f32;

        let mut rng = rand::rng();

        start_data.push(Body {
            mass: 0.3,
            position: Vec2::ZERO,
            velocity: Vec2::ZERO,
            acceleration: Vec2::ZERO,
            color: Color::WHITE,
            radius: 0.03,
        });

        for _ in 1..num_bodies {
            let theta = rng.random_range(0.0..2.0 * PI);
            let u1:f32 = rng.random_range(0.0..1.0);
            let u2:f32 = rng.random_range(0.0..1.0);


            // Uniform distribution by area
            //let r = (r_min.powi(2) + u * (r_max.powi(2) - r_min.powi(2))).sqrt();
            let r = 0.5*(u1*u2).ln();


            let position = Vec2::new(
                r * theta.cos(),
                r * theta.sin(),
            );

            start_data.push(
                Body {
                    mass: 0.1/num_bodies as f32,
                    position,
                    velocity: Vec2::ZERO,
                    acceleration: Vec2::ZERO,
                    color: Color {
                        r: 1.0,
                        g: 0.7,
                        b: 0.2,
                        a: 1.0,
                    },
                    radius: 0.01,
                },
            );
        }

        let start_bodies = Bodies {
            bodies: start_data,
        };

        start_bodies
    }

    pub fn center_of_mass(&self) -> Vec2 {
        let mass_sum: f32 = self.bodies.iter().map(|x| x.mass).sum();
        self.bodies.iter().map(|x| x.mass * x.position).sum::<Vec2>() / mass_sum
    }
}

pub struct BodiesBuffers {
    pub mass: Buffer,
    pub position: Buffer,
    pub old_position: Buffer,
    pub velocity: Buffer,
    pub acceleration: Buffer,
    pub color: Buffer,
    pub radius: Buffer,
}

impl BodiesBuffers {
    pub fn init_buffers(bodies: &Bodies, device: &Device) -> Self {
        let len = bodies.bodies.len();
        let mut mass_vec = Vec::with_capacity(len);
        let mut velocity_vec = Vec::with_capacity(len);
        let mut acceleration_vec = Vec::with_capacity(len);
        let mut position_vec = Vec::with_capacity(len);
        let mut old_position_vec = Vec::with_capacity(len);
        let mut color_vec = Vec::with_capacity(len);
        let mut radius_vec = Vec::with_capacity(len);

        for body in &bodies.bodies {
            mass_vec.push(body.mass);
            velocity_vec.push(body.velocity);
            acceleration_vec.push(body.acceleration);
            position_vec.push(body.position);
            old_position_vec.push(body.position);
            color_vec.push(color_to_array(body.color));
            radius_vec.push(body.radius);
        }

        let mass = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Mass Buffer"),
            contents: cast_slice(&mass_vec),
            usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
        });
        let velocity = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Velocity Buffer"),
            contents: cast_slice(&velocity_vec),
            usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
        });
        let acceleration = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Acceleration Buffer"),
            contents: cast_slice(&acceleration_vec),
            usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
        });
        let position = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Position Buffer"),
            contents: cast_slice(&position_vec),
            usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
        });
        let old_position = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Position Buffer"),
            contents: cast_slice(&old_position_vec),
            usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
        });
        let color = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Color Buffer"),
            contents: cast_slice(&color_vec),
            usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
        });
        let radius = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Radius Buffer"),
            contents: cast_slice(&radius_vec),
            usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
        });

        Self {
            mass,
            position,
            old_position,
            velocity,
            acceleration,
            color,
            radius,
        }
    }
}

fn color_to_array(c: Color) -> [f32; 4] {
    [c.r as f32, c.g as f32, c.b as f32, c.a as f32]
}
