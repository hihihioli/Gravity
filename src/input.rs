use crate::cam::Camera;
use glam::Vec2;
use std::collections::HashSet;
use winit::event::{ElementState, MouseButton};
use winit::keyboard::PhysicalKey;

pub struct Input {
    pub keys: HashSet<PhysicalKey>,
    pub mouse_down: bool,
    pub mouse_position: Vec2,
}

impl Input {
    pub fn new() -> Self {
        Self {
            keys: HashSet::new(),
            mouse_down: false,
            mouse_position: Vec2::ZERO,
        }
    }

    pub fn update_camera(&mut self, camera: &mut Camera, dt: f32) {
        for key in self.keys.iter() {
            match key {
                _ => {}
            }
        }
    }

    pub fn handle_key_press(
        &mut self,
        key: PhysicalKey,
        pressed: ElementState,
    ) {
        match pressed {
            ElementState::Pressed => {
                self.keys.insert(key);
            }
            ElementState::Released => {
                self.keys.remove(&key);
            }
        }
    }

    pub fn handle_mouse_press (
        &mut self,
        state: ElementState,
        button: MouseButton
    ) {
        if button == MouseButton::Left {
            match state {
                ElementState::Pressed => {
                    self.mouse_down = true;
                }
                ElementState::Released => {
                    self.mouse_down = false;
                }
            }
        }
    }
}
