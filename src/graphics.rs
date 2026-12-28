use crate::cam::Camera;
use crate::compute::ComputeResources;
use crate::egui_resources::EguiResources;
use crate::shaderpass::ShaderResources;
use egui_wgpu::ScreenDescriptor;
use glam::Vec2;
use std::sync::Arc;
use wgpu::{
    Color, CommandEncoderDescriptor, ComputePassDescriptor,
    CurrentSurfaceTexture::{Lost, Occluded, Outdated, Suboptimal, Success, Timeout, Validation},
    Device, DeviceDescriptor, Features, Instance, LoadOp, Operations, PresentMode, Queue,
    RenderPassColorAttachment, RenderPassDescriptor, RequestAdapterOptions, StoreOp, Surface,
    SurfaceConfiguration, TextureViewDescriptor,
};
use winit::dpi::PhysicalSize;
use winit::window::Window;
use crate::PHYSICS_STEP;
const WORKGROUP_SIZE: u32 = 128;

pub struct GpuState {
    // This is controlled by wgpu
    pub window: Arc<Window>,
    size: PhysicalSize<u32>,

    instance: Instance,
    surface: Surface<'static>,

    device: Device,
    queue: Queue,

    config: SurfaceConfiguration,

    compute_resources: ComputeResources,
    shader_resources: ShaderResources,

    pub camera: Camera,

    pub egui_resources: EguiResources,

    pub num_bodies: u32,
    pub pre_num_bodies: u32,
}

impl GpuState {
    pub async fn new(window: Arc<Window>) -> Self {
        let num_bodies = 3000;

        // initialize everything
        let size = window.inner_size();

        println!("{size:?}");
        let instance = Instance::default(); // this interfaces into wgpu. everything stems from here

        // surface is created by wgpu using our winit window
        let surface = instance.create_surface(window.clone()).unwrap(); // this is what we render to

        let adapter = instance
            .request_adapter(&RequestAdapterOptions {
                compatible_surface: Some(&surface), // make sure the chosen gpu is compatible with our window
                ..Default::default()
            })
            .await
            .unwrap(); // this represents the underlying gpu and driver
        let limits = adapter.limits();

        let (device, queue) = adapter
            .request_device(&DeviceDescriptor {
                label: None,
                required_features: Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES,
                required_limits: limits,
                experimental_features: Default::default(),
                memory_hints: Default::default(),
                trace: Default::default(),
            })
            .await
            .unwrap(); // a connection to the gpu and what we submit commands to
        let mut config = surface
            .get_default_config(&adapter, size.width, size.height)
            .unwrap(); // get the config
        config.present_mode = PresentMode::Fifo;
        println!("{:?}", config.format);

        println!("Adapter info {:?}", adapter.get_info());

        surface.configure(&device, &config);

        let camera = Camera::new(Vec2::new(size.width as f32, size.height as f32));
        let compute_resources = ComputeResources::new(&device, num_bodies);
        let shader_resources = ShaderResources::new(
            &device,
            config.format,
            &compute_resources.bodies_buffers,
            &camera,
            size,
        );

        let egui_resources = EguiResources::new(window.clone(), &device, config.format);

        Self {
            window,
            size,
            instance,
            surface,
            device,
            queue,
            config,
            compute_resources,
            shader_resources,
            camera,
            egui_resources,
            num_bodies,
            pre_num_bodies: num_bodies,
        }
    }

    pub fn configure_surface(&self) {
        self.surface.configure(&self.device, &self.config);
    }

    pub fn resize(&mut self, new_size: PhysicalSize<u32>) {
        let size = PhysicalSize::new(new_size.width.max(1), new_size.height.max(1));
        self.config.width = size.width;
        self.config.height = size.height;
        self.size = size;
        self.camera.size = Vec2::new(size.width as f32, size.height as f32);
        self.shader_resources.uniforms.update(&self.camera, size, 0.0,self.shader_resources.r_mul);

        self.configure_surface(); //reconfigure the surface with the new dimensions
        self.window.request_redraw();
    }

    pub fn render(&mut self, num_computations: i32, timescale: &mut f32, frame_dt: f32, alpha: f32) {
        let frame = match self.surface.get_current_texture() {
            Success(frame) => frame,      //the frame
            Timeout | Occluded => return, // try again later
            Suboptimal(frame) => {
                // reconfigure surface
                drop(frame);
                self.configure_surface();
                return;
            }
            Outdated => {
                self.configure_surface();
                return;
            } // reconfigure the surface
            Lost => {
                // recreate the surface
                self.surface = self.instance.create_surface(self.window.clone()).unwrap();
                self.configure_surface();
                return;
            }
            Validation => {
                panic!("Surface validation error")
            }
        };

        //Update some buffers
        self.compute_resources.shader_params.update_dt(PHYSICS_STEP * num_computations.signum() as f32);
        self.compute_resources.update_uniform_buffer(&self.queue);
        self.shader_resources
            .uniforms
            .update(&self.camera, self.size, alpha,self.shader_resources.r_mul);
        self.shader_resources.update_uniform_buffer(&self.queue);

        let frame_view = frame.texture.create_view(&TextureViewDescriptor::default());

        let mut encoder = self
            .device
            .create_command_encoder(&CommandEncoderDescriptor { label: None });

        {
            let mut cpass = encoder.begin_compute_pass(&ComputePassDescriptor {
                label: Some("Compute Pass"),
                timestamp_writes: None,
            });
            cpass.set_bind_group(0, &self.compute_resources.uniform_bind_group, &[]);
            cpass.set_bind_group(1, &self.compute_resources.body_bind_group, &[]);

            //init if first frame
            if self.compute_resources.shader_params.frame_count == 0 {
                cpass.set_pipeline(&self.compute_resources.gravity_pipeline);
                cpass.dispatch_workgroups(self.num_bodies.div_ceil(WORKGROUP_SIZE), 1, 1);
                cpass.set_pipeline(&self.compute_resources.init_pipeline);
                cpass.dispatch_workgroups(self.num_bodies.div_ceil(WORKGROUP_SIZE), 1, 1);

            }

            //loop here for multiple substeps
             for _ in 0..num_computations.unsigned_abs() {
                cpass.set_pipeline(&self.compute_resources.position_pipeline);
                cpass.dispatch_workgroups(self.num_bodies.div_ceil(WORKGROUP_SIZE), 1, 1);
                cpass.set_pipeline(&self.compute_resources.gravity_pipeline);
                cpass.dispatch_workgroups(self.num_bodies.div_ceil(WORKGROUP_SIZE), 1, 1);
                self.compute_resources.shader_params.increment_frame_count();
            }
        }
        {
            let mut rpass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("Render Pass"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &frame_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(Color::BLACK),
                        store: StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

            rpass.set_pipeline(&self.shader_resources.pipeline);
            rpass.set_bind_group(0, &self.shader_resources.bind_group, &[]);

            rpass.draw(0..6, 0..self.num_bodies)
        }

        //render egui stuffs
        let raw_input = self.egui_resources.state.take_egui_input(&self.window);
        let mut full_output = self.egui_resources.context.run_ui(raw_input, |ui| {
            egui::Window::new(format!("{:.2} FPS", 1.0 / frame_dt))
                .id(egui::Id::unique("window1"))
                .default_pos([16.0, 16.0])
                .default_size([400.0, 300.0])
                .show(ui.ctx(), |ui| {
                    ui.set_max_width(ui.available_width());

                    ui.scope(|ui| {
                        ui.label("Zoom");
                        let spacing = ui.spacing();
                        let value_box_width = spacing.interact_size.x.max(100.0);
                        ui.spacing_mut().slider_width =
                            (ui.available_width() - value_box_width - spacing.item_spacing.x)
                                .max(0.0);

                        ui.add(egui::Slider::new(&mut self.camera.zoom, 2.0..=32000.0))
                    });
                    ui.scope(|ui| {
                        ui.label("Timescale");
                        let spacing = ui.spacing();
                        let value_box_width = spacing.interact_size.x.max(100.0);
                        ui.spacing_mut().slider_width =
                            (ui.available_width() - value_box_width - spacing.item_spacing.x)
                                .max(0.0);

                        ui.add(egui::Slider::new(timescale, -50.0..=50.0))
                    });
                    ui.scope(|ui| {
                        ui.label("R Scale");
                        let spacing = ui.spacing();
                        let value_box_width = spacing.interact_size.x.max(100.0);
                        ui.spacing_mut().slider_width =
                            (ui.available_width() - value_box_width - spacing.item_spacing.x)
                                .max(0.0);

                        ui.add(egui::Slider::new(&mut self.shader_resources.r_mul, -2.0..=2.0))
                    });
                    ui.scope(|ui| {
                        if ui.button("Reset").clicked() {
                            self.num_bodies = self.pre_num_bodies;
                            self.compute_resources.reset_bodies(self.num_bodies,&self.device, &mut self.shader_resources);
                        }
                        ui.add(
                            egui::DragValue::new(&mut self.pre_num_bodies)
                                .speed(40.0)
                                .range(0..=1_000_000)
                                .suffix(" Bodies"),
                        );
                    });
                });
        });
        self.egui_resources
            .state
            .handle_platform_output(&self.window, full_output.platform_output);
        let triangles = self
            .egui_resources
            .context
            .tessellate(full_output.shapes, full_output.pixels_per_point);

        for (id, deltas) in full_output.textures_delta.set.drain() {
            for delta in deltas {
                self.egui_resources
                    .renderer
                    .update_texture(&self.device, &self.queue, id, &delta);
            }
        }

        let screen_descriptor = ScreenDescriptor {
            size_in_pixels: [self.config.width, self.config.height],
            pixels_per_point: full_output.pixels_per_point,
        };

        self.egui_resources.renderer.update_buffers(
            &self.device,
            &self.queue,
            &mut encoder,
            &triangles,
            &screen_descriptor,
        );

        {
            let rpass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("Egui Pass"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &frame_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Load,
                        store: StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

            self.egui_resources.renderer.render(
                &mut rpass.forget_lifetime(),
                &triangles,
                &screen_descriptor,
            );
        }

        self.queue.submit(Some(encoder.finish()));

        for id in &full_output.textures_delta.free {
            self.egui_resources.renderer.free_texture(id);
        }

        self.window.pre_present_notify();
        self.queue.present(frame);
    }
}
