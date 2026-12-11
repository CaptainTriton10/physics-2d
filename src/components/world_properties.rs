pub struct WorldProperties {
    pub gravity: f32,
    pub sim_speed: f32,
    pub halted: bool,
}

impl WorldProperties {
    pub fn new() -> Self {
        Self {
            gravity: 10.0,
            sim_speed: 1.0,
            halted: false,
        }
    }
}
