use macroquad::{input::mouse_position, math::Circle, prelude::camera::mouse};

use super::utils::Shape;

#[derive(Copy, Clone, Debug)]
pub struct Renderer {
    pub shape: Shape,
    pub selected: bool,
}

impl Renderer {
    pub fn new(shape: Shape) -> Self {
        Self {
            shape: shape,
            selected: false,
        }
    }
}
