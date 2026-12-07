use macroquad::prelude::*;

#[derive(Copy, Clone, Debug)]
pub struct Transform {
    pub position: Vec2,
}

impl Transform {
    pub fn new(position: Vec2) -> Self {
        Self {
            position: position
        }
    }
}