use egui_macroquad::egui::{self, Context};
use hecs::World;

use crate::components::WorldProperties;

pub fn draw(ctx: &Context, world: &mut World, properties: &mut WorldProperties) {
    egui::Window::new("World Properties")
        .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-10.0, 130.0))
        .show(ctx, |ui| {
            ui.add(egui::Slider::new(&mut properties.gravity, -10.0..=10.0).text("Gravity"));
            ui.add(egui::Slider::new(&mut properties.sim_speed, 0.0..=1.0).text("Sim Speed"));

            let freeze_text = if properties.halted {
                "Unfreeze"
            } else {
                "Freeze"
            };

            if ui.button(freeze_text).clicked() {
                properties.halted = !properties.halted;
            }

            if ui.button("Remove All").clicked() {
                world.clear();
            }
        });
}
