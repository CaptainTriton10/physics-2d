use super::utils::Shape;

#[derive(Copy, Clone, Debug)]
pub struct Collider {
    pub shape: Shape,
}

impl Collider {
    pub fn new(shape: Shape) -> Self {
        Self {
            shape: shape
        }
    }
}