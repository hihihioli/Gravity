mod app;
mod body;
mod cam;
mod circles;
mod compute;
mod egui_resources;
mod graphics;
mod input;
mod shaderpass;

use app::App;
use winit::event_loop::{ControlFlow, EventLoop};

pub const PHYSICS_STEP: f32 = 1.0 / 60.0;
pub const EPSILON: f32 = 0.01;

fn main() {
    let event_loop = EventLoop::new().unwrap();
    let mut app = App::new();

    event_loop.set_control_flow(ControlFlow::Poll);
    event_loop.run_app(&mut app).unwrap();
}
