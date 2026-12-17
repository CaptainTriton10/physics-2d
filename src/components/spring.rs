use macroquad::prelude::Vec2;

// TODO: Target length

pub struct Spring {
    pub origin: Vec2,
    pub k_constant: f32,
}

impl Spring {
    pub fn new(origin: Vec2, k: f32) -> Self {
        Self {
            origin: origin,
            k_constant: k,
        }
    }
}
