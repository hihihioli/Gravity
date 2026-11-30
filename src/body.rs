use std::f32::consts::PI;
use bytemuck::cast_slice;
use glam::Vec2;
use wgpu::util::{BufferInitDescriptor, DeviceExt};
use wgpu::{Buffer, BufferUsages, Color, Device};
use rand::{Rng, RngExt};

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
        let mut start_data = vec![Body {
            position: Vec2::new(0.0, 0.0),
            color: Color::WHITE,
            ..Default::default()
        }];
        let r_min = 1.0f32;
        let r_max = 5.0f32;

        let mut rng = rand::rng();
        for i in 0..num_bodies - 1 {
            let theta = rng.random_range(0.0..2.0 * PI);
            let u = rng.random_range(0.0..1.0);

            // Uniform distribution by area
            let r = (r_min.powi(2) + u * (r_max.powi(2) - r_min.powi(2))).sqrt();

            let position = Vec2::new(
                r * theta.cos(),
                r * theta.sin(),
            );

            start_data.push(
                Body {
                    mass: 0.01,
                    position,
                    velocity: Vec2::ZERO,
                    acceleration: Vec2::ZERO,
                    color: Color {
                        r: 1.0,
                        g: rng.random_range(0.6..1.0),
                        b: rng.random_range(0.2..0.7),
                        a: 1.0,
                    },
                    radius: 0.1,
                },
            );
        }

        let mut start_bodies = Bodies {
            bodies: start_data,
        };

        start_bodies.update_accelerations();

        let (star, others) = start_bodies.bodies.split_at_mut(1);
        let star = &mut star[0];
        for body in others {
            let radial = body.position - star.position;
            let r = radial.length();
            let radial_unit = radial / r;

            let relative_acceleration = body.acceleration - star.acceleration;
            let inward_acceleration = -relative_acceleration.dot(radial_unit);

            let speed = (r * inward_acceleration.max(0.0)).sqrt();

            let tangent = Vec2::new(-radial_unit.y, radial_unit.x);

            body.velocity = tangent * speed;
        }

        start_bodies
    }
    pub fn update_accelerations(&mut self) {
        let num_bodies = self.bodies.len();
        for i in 0..num_bodies {
            let mut acceleration_sum = Vec2::ZERO;
            for j in 0..num_bodies {
                if i==j {
                    continue;
                }
                let difference = self.bodies[j].position - self.bodies[i].position;
                let inv_dist = 1.0 / (difference.length_squared() + 0.0001).sqrt();
                acceleration_sum += self.bodies[j].mass * difference * inv_dist.powi(3);
            }
            self.bodies[i].acceleration = acceleration_sum;
        }
    }
}

pub struct BodiesBuffers {
    pub mass_buffer: Buffer,
    pub position_buffer: Buffer,
    pub velocity_buffer: Buffer,
    pub acceleration_buffer: Buffer,
    pub color_buffer: Buffer,
    pub radius_buffer: Buffer,
}

impl BodiesBuffers {
    pub fn init_buffers(bodies: &Bodies, device: &Device) -> Self {
        let len = bodies.bodies.len();
        let mut mass_vec = Vec::with_capacity(len);
        let mut velocity_vec = Vec::with_capacity(len);
        let mut acceleration_vec = Vec::with_capacity(len);
        let mut position_vec = Vec::with_capacity(len);
        let mut color_vec = Vec::with_capacity(len);
        let mut radius_vec = Vec::with_capacity(len);

        for body in &bodies.bodies {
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
