use crate::cam::Camera;
use bytemuck::{Pod, Zeroable, cast_slice};
use wgpu::util::{BufferInitDescriptor, DeviceExt};
use wgpu::{
    BindGroup, BindGroupDescriptor, BindGroupEntry, BindGroupLayout, BindGroupLayoutDescriptor,
    BindGroupLayoutEntry, BindingType, Buffer, BufferBindingType, BufferUsages, Device,
    FragmentState, PipelineLayoutDescriptor, Queue, RenderPipeline, RenderPipelineDescriptor,
    ShaderStages, TextureFormat, VertexState, include_wgsl,
};
use winit::dpi::PhysicalSize;

pub struct ShaderResources {
    pub pipeline: RenderPipeline,
    pub bind_group: BindGroup,
    pub bind_group_layout: BindGroupLayout,
    pub uniforms: Uniforms,
    pub uniforms_buffer: Buffer,
}

impl ShaderResources {
    pub fn new(
        device: &Device,
        format: TextureFormat,
        circle_buffer: &Buffer,
        camera: &Camera,
        size: PhysicalSize<u32>,
    ) -> Self {
        let shader = device.create_shader_module(include_wgsl!("shader.wgsl"));

        let uniforms = Uniforms::new(size.into(), camera);
        let uniforms_buffer = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Uniforms Buffer"),
            contents: cast_slice(&[uniforms]),
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
        });

        let bind_group_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("Shader Bind Group Layout"),
            entries: &[
                BindGroupLayoutEntry {
                    binding: 0,
                    visibility: ShaderStages::VERTEX,
                    ty: BindingType::Buffer {
                        ty: BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                BindGroupLayoutEntry {
                    binding: 1,
                    visibility: ShaderStages::VERTEX,
                    ty: BindingType::Buffer {
                        ty: BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });

        let bind_group = device.create_bind_group(&BindGroupDescriptor {
            label: Some("Shader Bind Group"),
            layout: &bind_group_layout,
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: circle_buffer.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: uniforms_buffer.as_entire_binding(),
                },
            ],
        });

        let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("Shader Pipeline Layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });

        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("Shader Render Pipeline"),
            layout: Some(&pipeline_layout),
            vertex: VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });

        Self {
            pipeline,
            bind_group,
            bind_group_layout,
            uniforms,
            uniforms_buffer,
        }
    }

    pub fn update_uniform_buffer(&mut self, queue: &Queue) {
        queue.write_buffer(&self.uniforms_buffer, 0, cast_slice(&[self.uniforms]))
    }
}

#[repr(C)]
#[derive(Debug, Copy, Clone, Pod, Zeroable)]
pub struct Uniforms {
    dimensions: [f32; 2],
    cam_center: [f32; 2],
    cam_zoom: f32,
    alpha: f32,
    _padding: [u32; 2],
}

impl Uniforms {
    pub fn new(dimensions: [f32; 2], cam: &Camera) -> Self {
        Self {
            dimensions,
            cam_center: cam.center.into(),
            cam_zoom: cam.zoom,
            alpha: 0.0,
            _padding: [0, 0],
        }
    }

    pub fn update(&mut self, cam: &Camera, dimensions: PhysicalSize<u32>, alpha: f32) {
        self.cam_center = cam.center.into();
        self.cam_zoom = cam.zoom;
        self.dimensions = dimensions.into();
        self.alpha = alpha;
    }
}
