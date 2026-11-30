use crate::cam::Camera;
use glam::Vec2;
use std::collections::HashSet;
use winit::event::{ElementState, MouseButton};
use winit::keyboard::PhysicalKey;

pub struct Input {
    pub keys: HashSet<PhysicalKey>,
    pub mouse_down: bool,
    pub mouse_position: Vec2,
    pub mouse_delta: Vec2,
    pub zoom_delta: f32,
}

impl Input {
    pub fn new() -> Self {
        Self {
            keys: HashSet::new(),
            mouse_down: false,
            mouse_position: Vec2::ZERO,
            mouse_delta: Vec2::ZERO,
            zoom_delta: 0.0,
        }
    }

    pub fn update_camera(&mut self, camera: &mut Camera) {
        if self.mouse_down {
            camera.center -=
                camera.physical_to_world(&self.mouse_delta) - camera.physical_to_world(&Vec2::ZERO);
        }

        if self.zoom_delta != 0.0 {
            let prev = camera.physical_to_world(&self.mouse_position);
            camera.zoom *= self.zoom_delta.exp();
            camera.zoom = camera.zoom.clamp(2.0, 32000.0);
            let new = camera.physical_to_world(&self.mouse_position);
            camera.center += prev - new;
        }

        for key in self.keys.iter() {
            match key {
                _ => {}
            }
        }
    }

    pub fn handle_key_press(&mut self, key: PhysicalKey, pressed: ElementState) {
        match pressed {
            ElementState::Pressed => {
                self.keys.insert(key);
            }
            ElementState::Released => {
                self.keys.remove(&key);
            }
        }
    }

    pub fn handle_mouse_press(&mut self, state: ElementState, button: MouseButton) {
        if button == MouseButton::Left {
            match state {
                ElementState::Pressed => {
                    self.mouse_delta = Vec2::ZERO;
                    self.mouse_down = true;
                }
                ElementState::Released => {
                    self.mouse_down = false;
                }
            }
        }
    }

    pub fn reset(&mut self) {
        self.mouse_delta = Vec2::ZERO;
        self.zoom_delta = 0.0;
    }
}
