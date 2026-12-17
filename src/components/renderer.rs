#[derive(Copy, Clone, Debug, PartialEq)]
pub enum RenderShape {
    Circle { radius: f32 },
    Marker { size: f32 },
}

#[derive(Copy, Clone, Debug)]
pub struct Renderer {
    pub shape: RenderShape,
    pub selected: bool,
}

impl Renderer {
    pub fn new(shape: RenderShape) -> Self {
        Self {
            shape: shape,
            selected: false,
        }
    }
}
