use macroquad::prelude::*;

#[derive(Copy, Clone, Debug)]
pub struct Rigidbody {
    pub velocity: Vec2,
    pub mass: f32,
    pub is_static: bool,
}

impl Rigidbody {
    pub fn new(mass: f32) -> Self {
        Self {
            velocity: Vec2::ZERO,
            mass: mass,
            is_static: false,
        }
    }

    pub fn force(&mut self, force: Vec2) {
        self.velocity += force / self.mass;
    }
}
