use crate::body::{Bodies, Body};
use crate::circles::Circle;
use bytemuck::{Pod, Zeroable};
use glam::Vec2;
use wgpu::util::{BufferInitDescriptor, DeviceExt};
use wgpu::{include_spirv, BindGroup, BindGroupDescriptor, BindGroupEntry, BindGroupLayoutDescriptor, BindGroupLayoutEntry, BindingType, Buffer, BufferBindingType, BufferUsages, Color, ComputePipeline, ComputePipelineDescriptor, Device, PipelineLayoutDescriptor, Queue, ShaderStages};

pub struct ComputeResources {
    pub pipeline: ComputePipeline,
    pub shader_params: ShaderParams,
    pub uniform_bind_group: BindGroup,
    pub uniform_buffer: Buffer,
    pub circle_buffer: Buffer,
    pub body_bind_group: BindGroup,
    pub bodies: Bodies,
}

impl ComputeResources {
    pub fn new(device: &Device, num_circles: u32) -> Self {
        let shader_params = ShaderParams::new();
        let compute_shader = device.create_shader_module(include_spirv!("compute.spv"));

        let start_data = vec![
            Body::default(),
            Body {
                position: Vec2::new(3.0,0.0),
                color: Color::GREEN,
                ..Default::default()
            }
        ];
        let bodies = Bodies::init_buffers(&start_data, device);

        let circle_buffer = Circle::create_buffer(device, num_circles);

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
                    resource: bodies.mass_buffer.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: bodies.position_buffer.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 2,
                    resource: bodies.velocity_buffer.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 3,
                    resource: bodies.acceleration_buffer.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 4,
                    resource: bodies.color_buffer.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 5,
                    resource: bodies.radius_buffer.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 6,
                    resource: circle_buffer.as_entire_binding(),
                },
            ],
        });

        let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("Compute Pipeline Layout"),
            bind_group_layouts: &[
                Some(&uniform_bind_group_layout),
                Some(&body_bind_group_layout),
            ],
            immediate_size: 0,
        });

        let pipeline = device.create_compute_pipeline(&ComputePipelineDescriptor {
            label: Some("Compute Pipeline"),
            layout: Some(&pipeline_layout),
            module: &compute_shader,
            entry_point: Some("main"),
            compilation_options: Default::default(),
            cache: None,
        });

        Self {
            pipeline,
            shader_params,
            uniform_bind_group,
            uniform_buffer,
            bodies,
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
    frame_count: u32,
}

impl ShaderParams {
    fn new() -> Self {
        Self { frame_count: 0 }
    }

    pub fn increment_frame_count(&mut self) {
        self.frame_count += 1;
    }
}
