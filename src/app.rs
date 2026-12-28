use crate::graphics::GpuState;
use crate::input::Input;
use glam::Vec2;
use std::sync::Arc;
use std::time::Instant;
use winit::event::{KeyEvent, MouseScrollDelta};
use winit::window::Fullscreen;
use winit::{
    application::ApplicationHandler,
    event::WindowEvent::{self, CloseRequested, RedrawRequested, Resized},
    event_loop::ActiveEventLoop,
    window::{WindowAttributes, WindowId},
};
use crate::PHYSICS_STEP;

pub struct App {
    // This is controlled by winit
    gpu: Option<GpuState>,
    input: Input,
    instant: Instant,
    avg_frame_time_ms: f64,
    avg_fps: f32,
    num: u64,
    display_time: f64,
    accumulator: f32,
    timescale: f32,
}

impl App {
    pub fn new() -> Self {
        Self {
            gpu: None,
            input: Input::new(),
            instant: Instant::now(),
            avg_frame_time_ms: 0.0,
            avg_fps: 0.0,
            num: 0,
            display_time: 0.0,
            accumulator: 0.0,
            timescale: 1.0,
        }
    }
}

impl ApplicationHandler for App {
    // necessary for winit to run the app
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.gpu.is_some() {
            // ignore a recreation request
            return;
        }
        let window_attributes = WindowAttributes::default()
            .with_title("Wgpu Intro")
            .with_fullscreen(Some(Fullscreen::Borderless(None)));
        let window = Arc::new(event_loop.create_window(window_attributes).unwrap());

        let gpu = pollster::block_on(GpuState::new(window));

        self.gpu = Some(gpu);
        self.instant = Instant::now();
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        let Some(gpu) = self.gpu.as_mut() else {
            return;
        };

        //egui stuff
        let response = gpu
            .egui_resources
            .state
            .on_window_event(&gpu.window, &event);
        if response.consumed {
            return;
        }

        match event {
            Resized(size) => gpu.resize(size),
            CloseRequested => {
                event_loop.exit();
            }
            RedrawRequested => {
                let elapsed = self.instant.elapsed();

                let frame_time = elapsed.as_secs_f64() * 1000.0;
                if frame_time != 0.0 {
                    self.avg_frame_time_ms = self.avg_frame_time_ms * (self.num as f64 / (self.num as f64 + 1.0));
                    self.avg_frame_time_ms += frame_time / (self.num as f64 + 1.0);
                    self.num += 1;
                }
                if self.display_time <= 0.0 {
                    gpu.window
                        .set_title(format!("Frame time: {:.4} ms", self.avg_frame_time_ms).as_str());
                    self.display_time = 1000.0;
                    self.num = 0;
                    self.avg_fps = 1000.0 / self.avg_frame_time_ms as f32;
                }
                self.display_time -= frame_time;
                self.instant = Instant::now();

                self.input.update_camera(&mut gpu.camera);

                let dt = elapsed.as_secs_f32().min(0.1);
                self.accumulator += dt * self.timescale;
                let num_computations = (self.accumulator/PHYSICS_STEP).trunc() as i32;
                self.accumulator -= num_computations as f32 * PHYSICS_STEP;
                gpu.render(num_computations, &mut self.timescale, self.avg_fps, self.accumulator.abs() / PHYSICS_STEP);
                self.input.reset();
            }
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        physical_key: key,
                        state: pressed,
                        ..
                    },
                ..
            } => self.input.handle_key_press(key, pressed),
            WindowEvent::MouseInput {
                device_id: _,
                state,
                button,
            } => {
                self.input.handle_mouse_press(state, button);
            }
            WindowEvent::CursorMoved {
                device_id: _,
                position,
            } => {
                let new_position = Vec2::new(position.x as f32, position.y as f32);
                let delta = new_position - self.input.mouse_position;
                self.input.mouse_delta += delta;
                self.input.mouse_position = new_position;
            }
            WindowEvent::MouseWheel {
                device_id: _,
                delta,
                phase: _,
            } => {
                match delta {
                    MouseScrollDelta::LineDelta(_, y) => {
                        self.input.zoom_delta += y * 0.05;
                    }
                    MouseScrollDelta::PixelDelta(pos) => {
                        self.input.zoom_delta += pos.y as f32 * 0.001;
                    }
                }
            },
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(gpu) = &self.gpu {
            gpu.window.request_redraw();
        }
    }
}
