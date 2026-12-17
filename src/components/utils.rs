use macroquad::prelude::*;
use std::any::Any;

#[derive(Copy, Clone, Debug)]
pub enum Shape {
    Circle { radius: f32 },
}

#[allow(unused)]
pub fn debug_print_value(value: &dyn Any) {
    let mut value_str = String::new();

    if let Some(f) = value.downcast_ref::<f32>() {
        value_str.push_str(&f.to_string());
    } else if let Some(b) = value.downcast_ref::<bool>() {
        value_str.push_str(&b.to_string());
    } else if let Some(v) = value.downcast_ref::<Vec2>() {
        value_str.push_str(&format!("[{:.2}, {:.2}]", v.x, v.y))
    }

    print!("{:<18}", value_str);
}
