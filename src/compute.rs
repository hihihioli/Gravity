use crate::body::{Bodies, BodiesBuffers};
use bytemuck::{Pod, Zeroable};
use glam::Vec2;
use wgpu::util::{BufferInitDescriptor, DeviceExt};
use wgpu::{include_spirv, BindGroup, BindGroupDescriptor, BindGroupEntry, BindGroupLayout, BindGroupLayoutDescriptor, BindGroupLayoutEntry, BindingType, Buffer, BufferBindingType, BufferUsages, ComputePipeline, ComputePipelineDescriptor, Device, PipelineLayoutDescriptor, Queue, ShaderStages};
use crate::EPSILON;
use crate::shaderpass::ShaderResources;

pub struct ComputeResources {
    pub gravity_pipeline: ComputePipeline,
    pub position_pipeline: ComputePipeline,
    pub init_pipeline: ComputePipeline,
    pub shader_params: ShaderParams,
    pub uniform_bind_group: BindGroup,
    pub uniform_buffer: Buffer,
    pub body_bind_group: BindGroup,
    pub body_bind_group_layout: BindGroupLayout,
    pub bodies_buffers: BodiesBuffers,
}

impl ComputeResources {
    pub fn new(device: &Device, num_bodies: u32) -> Self {
        let compute_shader = device.create_shader_module(include_spirv!("compute.spv"));

        let bodies = Bodies::start_data(num_bodies);
        let bodies_buffers = BodiesBuffers::init_buffers(&bodies, device);

        let shader_params = ShaderParams::new(num_bodies,bodies.center_of_mass());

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

        let body_bind_group = Self::create_bind_group(&bodies_buffers, device, &body_bind_group_layout);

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

        let init_pipeline = device.create_compute_pipeline(&ComputePipelineDescriptor {
            label: Some("Init Pipeline"),
            layout: Some(&pipeline_layout),
            module: &compute_shader,
            entry_point: Some("init_velocity"),
            compilation_options: Default::default(),
            cache: None,
        });

        Self {
            gravity_pipeline,
            position_pipeline,
            init_pipeline,
            shader_params,
            uniform_bind_group,
            uniform_buffer,
            bodies_buffers,
            body_bind_group,
            body_bind_group_layout,
        }
    }

    pub fn update_uniform_buffer(&mut self, queue: &Queue) {
        queue.write_buffer(
            &self.uniform_buffer,
            0,
            bytemuck::cast_slice(&[self.shader_params]),
        )
    }

    pub fn create_bind_group(bodies_buffers: &BodiesBuffers, device: &Device, body_bind_group_layout: &BindGroupLayout) -> BindGroup {
        device.create_bind_group(&BindGroupDescriptor {
            label: Some("Body Bind Group"),
            layout: &body_bind_group_layout,
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: bodies_buffers.mass.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: bodies_buffers.velocity.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 2,
                    resource: bodies_buffers.acceleration.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 3,
                    resource: bodies_buffers.color.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 4,
                    resource: bodies_buffers.radius.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 5,
                    resource: bodies_buffers.old_position.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 6,
                    resource: bodies_buffers.position.as_entire_binding(),
                },

            ],
        })
    }

    pub fn reset_bodies(&mut self,num_bodies: u32, device: &Device, shader_resources: &mut ShaderResources) {
        let bodies = Bodies::start_data(num_bodies);
        self.bodies_buffers = BodiesBuffers::init_buffers(&bodies, device);
        self.body_bind_group = Self::create_bind_group(&self.bodies_buffers, device, &self.body_bind_group_layout);
        self.shader_params = ShaderParams::new(num_bodies,bodies.center_of_mass());
        shader_resources.bind_group = ShaderResources::create_bind_group(&self.bodies_buffers, device, &shader_resources.bind_group_layout, &shader_resources.uniforms_buffer);
    }
}

#[repr(C)]
#[derive(Debug, Copy, Clone, Pod, Zeroable)]
pub struct ShaderParams {
    center_mass: [f32;2],
    pub frame_count: u32,
    dt: f32,
    num_bodies: u32,
    epsilon_squared: f32,
}

impl ShaderParams {
    fn new(num_bodies: u32, center_mass: Vec2,) -> Self {
        Self {
            frame_count: 0,
            dt: 0.0,
            num_bodies,
            epsilon_squared: EPSILON*EPSILON,
            center_mass: center_mass.into(),
        }
    }

    pub fn increment_frame_count(&mut self) {
        self.frame_count += 1;
    }

    pub fn update_dt(&mut self, dt: f32) {
        self.dt = dt;
    }
}
