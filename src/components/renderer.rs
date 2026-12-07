use super::utils::Shape;

#[derive(Copy, Clone, Debug)]
pub struct Renderer {
    pub shape: Shape,
}

impl Renderer {
    pub fn new(shape: Shape) -> Self {
        Self {
            shape: shape
        }
    }
}