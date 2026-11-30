use crate::body::{Bodies, BodiesBuffers, Body};
use crate::circles::Circle;
use bytemuck::{Pod, Zeroable};
use glam::Vec2;
use wgpu::util::{BufferInitDescriptor, DeviceExt};
use wgpu::{
    BindGroup, BindGroupDescriptor, BindGroupEntry, BindGroupLayoutDescriptor,
    BindGroupLayoutEntry, BindingType, Buffer, BufferBindingType, BufferUsages, Color,
    ComputePipeline, ComputePipelineDescriptor, Device, PipelineLayoutDescriptor, Queue,
    ShaderStages, include_spirv,
};
use crate::EPSILON;

pub struct ComputeResources {
    pub gravity_pipeline: ComputePipeline,
    pub position_pipeline: ComputePipeline,
    pub shader_params: ShaderParams,
    pub uniform_bind_group: BindGroup,
    pub uniform_buffer: Buffer,
    pub circle_buffer: Buffer,
    pub body_bind_group: BindGroup,
    pub bodies_buffers: BodiesBuffers,
}

impl ComputeResources {
    pub fn new(device: &Device, num_bodies: u32) -> Self {
        let shader_params = ShaderParams::new(num_bodies);
        let compute_shader = device.create_shader_module(include_spirv!("compute.spv"));

        let bodies = Bodies::start_data(num_bodies);
        let bodies_buffers = BodiesBuffers::init_buffers(&bodies, device);

        let circle_buffer = Circle::create_buffer(device, num_bodies);

        let uniform_buffer = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Shader Parameters Uniform Buffer"),
            contents: bytemuck::cast_slice(&[shader_params]),
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
        });

        let uniform_bind_group_layout =
            device.create_bind_group_layout(&BindGroupLayoutDescriptor {
                label: Some("Shader Parameters Bind Group Layout"),
                entries: &[BindGroupLayoutEntry {
                    binding: 0,
                    visibility: ShaderStages::COMPUTE,
                    ty: BindingType::Buffer {
                        ty: BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });

        let uniform_bind_group = device.create_bind_group(&BindGroupDescriptor {
            label: Some("Shader Parameters Bind Group"),
            layout: &uniform_bind_group_layout,
            entries: &[BindGroupEntry {
                binding: 0,
                resource: uniform_buffer.as_entire_binding(),
            }],
        });

        let body_bind_group_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("Body Bind Group Layout"),
            entries: &[
                BindGroupLayoutEntry {
                    binding: 0,
                    visibility: ShaderStages::COMPUTE,
                    ty: BindingType::Buffer {
                        ty: BufferBindingType::Storage { read_only: false },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                BindGroupLayoutEntry {
                    binding: 1,
                    visibility: ShaderStages::COMPUTE,
                    ty: BindingType::Buffer {
                        ty: BufferBindingType::Storage { read_only: false },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                BindGroupLayoutEntry {
                    binding: 2,
                    visibility: ShaderStages::COMPUTE,
                    ty: BindingType::Buffer {
                        ty: BufferBindingType::Storage { read_only: false },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                BindGroupLayoutEntry {
                    binding: 3,
                    visibility: ShaderStages::COMPUTE,
                    ty: BindingType::Buffer {
                        ty: BufferBindingType::Storage { read_only: false },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                BindGroupLayoutEntry {
                    binding: 4,
                    visibility: ShaderStages::COMPUTE,
                    ty: BindingType::Buffer {
                        ty: BufferBindingType::Storage { read_only: false },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                BindGroupLayoutEntry {
                    binding: 5,
                    visibility: ShaderStages::COMPUTE,
                    ty: BindingType::Buffer {
                        ty: BufferBindingType::Storage { read_only: false },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                BindGroupLayoutEntry {
                    binding: 6,
                    visibility: ShaderStages::COMPUTE,
                    ty: BindingType::Buffer {
                        ty: BufferBindingType::Storage { read_only: false },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });

        let body_bind_group = device.create_bind_group(&BindGroupDescriptor {
            label: Some("Body Bind Group"),
            layout: &body_bind_group_layout,
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: bodies_buffers.mass_buffer.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: bodies_buffers.velocity_buffer.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 2,
                    resource: bodies_buffers.acceleration_buffer.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 3,
                    resource: bodies_buffers.color_buffer.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 4,
                    resource: bodies_buffers.radius_buffer.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 5,
                    resource: circle_buffer.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 6,
                    resource: bodies_buffers.position_buffer.as_entire_binding(),
                },

            ],
        });

        let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("Gravity Pipeline Layout"),
            bind_group_layouts: &[
                Some(&uniform_bind_group_layout),
                Some(&body_bind_group_layout),
            ],
            immediate_size: 0,
        });

        let gravity_pipeline = device.create_compute_pipeline(&ComputePipelineDescriptor {
            label: Some("Gravity Pipeline"),
            layout: Some(&pipeline_layout),
            module: &compute_shader,
            entry_point: Some("update_acceleration"),
            compilation_options: Default::default(),
            cache: None,
        });

        let position_pipeline = device.create_compute_pipeline(&ComputePipelineDescriptor {
            label: Some("Position Pipeline"),
            layout: Some(&pipeline_layout),
            module: &compute_shader,
            entry_point: Some("update_position"),
            compilation_options: Default::default(),
            cache: None,
        });

        Self {
            gravity_pipeline,
            position_pipeline,
            shader_params,
            uniform_bind_group,
            uniform_buffer,
            bodies_buffers,
            circle_buffer,
            body_bind_group,
        }
    }

    pub fn update_uniform_buffer(&mut self, queue: &Queue) {
        queue.write_buffer(
            &self.uniform_buffer,
            0,
            bytemuck::cast_slice(&[self.shader_params]),
        )
    }
}

#[repr(C)]
#[derive(Debug, Copy, Clone, Pod, Zeroable)]
pub struct ShaderParams {
    pub frame_count: u32,
    dt: f32,
    num_bodies: u32,
    epsilon_squared: f32,
}

impl ShaderParams {
    fn new(num_bodies: u32) -> Self {
        Self {
            frame_count: 0,
            dt: 0.0,
            num_bodies,
            epsilon_squared: EPSILON*EPSILON,
        }
    }

    pub fn increment_frame_count(&mut self) {
        self.frame_count += 1;
    }

    pub fn update_dt(&mut self, dt: f32) {
        self.dt = dt;
    }
}
