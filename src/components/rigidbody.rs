use macroquad::prelude::*;

#[derive(Copy, Clone, Debug)]
pub struct Rigidbody {
    pub velocity: Vec2,
    pub mass: f32,
    pub is_static: bool
}

impl Rigidbody {
    pub fn new(mass: f32) -> Self {
        Self {
            velocity: Vec2::ZERO,
            mass: mass,
            is_static: false
        }
    }

    pub fn new_static() -> Self {
        Self {
            velocity: Vec2::ZERO,
            mass: 0.0,
            is_static: true
        }
    }

    pub fn new_with_vel(mass: f32, velocity: Vec2) -> Self {
        Self {
            velocity: velocity,
            mass: mass,
            is_static: false
        }
    }

    pub fn force(&mut self, magnitude: f32) {
        self.velocity += magnitude / self.mass * get_frame_time();
    }
}