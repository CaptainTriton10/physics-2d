use egui_macroquad::egui::{self, Context, Ui};
use macroquad::miniquad::native::linux_x11::libx11::EnterWindowMask;

use crate::components::*;

fn transform_panel(ui: &mut Ui, transform: &mut Transform) {
    ui.label("Transform");
    ui.label(format!(
        "Position: [{} {}]",
        transform.position.x, transform.position.y
    ));
}

pub fn draw(ctx: &Context, selected_entity: Option<hecs::Entity>, world: &mut hecs::World) {
    egui::Window::new("Selected Object")
        .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-10.0, 270.0))
        .show(ctx, |ui| {
            if let Some(entity) = selected_entity {
                let object = world.entity(entity).unwrap();
                if let mut transform = object.query::<&mut Transform>().get().unwrap() {
                    transform_panel(ui, &mut transform);
                }
            }
        });
}
