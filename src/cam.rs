use glam::Vec2;

pub struct Camera {
    pub center: Vec2,
    pub zoom: f32,
    pub size: Vec2,
}

impl Camera {
    pub fn new(size: Vec2) -> Self {
        Self {
            center: Vec2::ZERO,
            zoom: 400.0,
            size,
        }
    }

    pub fn physical_to_world(&self, physical: &Vec2) -> Vec2 {
        Vec2::new(
            self.center.x + (physical.x - self.size.x / 2.0) / self.zoom,
            self.center.y - (physical.y - self.size.y / 2.0) / self.zoom,
        )
    }

    pub fn world_to_physical(&self, world: &Vec2) -> Vec2 {
        Vec2::new(
            self.size.x / 2.0 + (world.x - self.center.x) * self.zoom,
            self.size.y / 2.0 - (world.y - self.center.y) * self.zoom,
        )
    }
}
