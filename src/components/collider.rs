#[derive(Copy, Clone, Debug)]
pub enum ColliderShape {
    Circle { radius: f32 },
}

#[derive(Copy, Clone, Debug)]
pub struct Collider {
    pub shape: ColliderShape,
}

impl Collider {
    pub fn new(shape: ColliderShape) -> Self {
        Self { shape: shape }
    }
}
