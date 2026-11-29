use egui::{Context, ViewportId};
use egui_wgpu::{Renderer, RendererOptions};
use egui_winit::State;
use std::sync::Arc;
use wgpu::{Device, TextureFormat};
use winit::window::Window;

pub struct EguiResources {
    pub context: Context,
    pub state: State,
    pub renderer: Renderer,
}

impl EguiResources {
    pub fn new(window: Arc<Window>, device: &Device, format: TextureFormat) -> Self {
        let context = Context::default();
        let state = State::new(
            context.clone(),
            ViewportId::ROOT,
            &window,
            Some(window.scale_factor() as f32),
            None,
            None,
        );
        let renderer = Renderer::new(&device, format, RendererOptions::default());

        Self {
            context,
            state,
            renderer,
        }
    }
}
