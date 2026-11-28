use glam::Vec2;
use winit::dpi::PhysicalSize;

pub struct Camera {
    pub center: Vec2,
    pub zoom: f32,
}

impl Camera {
    pub fn new() -> Self {
        Self {
            center: Vec2::ZERO,
            zoom:0.0,
        }
    }

    pub fn physical_to_world(&self, physical: &Vec2, size: &Vec2) -> Vec2 {
        Vec2::new(
            self.center.x + (physical.x - size.x/2.0) / self.zoom,
            self.center.y - (physical.y - size.y/2.0) / self.zoom,
        )
    }

    pub fn world_to_physical(&self, world: &Vec2, size: &Vec2) -> Vec2 {
        Vec2::new(
            size.x / 2.0 + (world.x - self.center.x) * self.zoom,
            size.y / 2.0 - (world.y - self.center.y) * self.zoom,
        )
    }
}
