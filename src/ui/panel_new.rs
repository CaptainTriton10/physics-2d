use egui_macroquad::egui::{self, Context};
use hecs::World;

pub struct NewObjectProperties {
    pub mass: f32,
    pub radius: f32,
    pub is_static: bool,
}

impl NewObjectProperties {
    pub fn new() -> Self {
        Self {
            mass: 5.0,
            radius: 25.0,
            is_static: false,
        }
    }
}

pub fn draw(ctx: &Context, world: &World, properties: &mut NewObjectProperties) {
    egui::Window::new("New Object")
        .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-10.0, 10.0))
        .show(ctx, |ui| {
            ui.add(egui::Slider::new(&mut properties.mass, 0.0..=20.0).text("Mass"));
            ui.add(egui::Slider::new(&mut properties.radius, 1.0..=200.0).text("Radius"));
            ui.checkbox(&mut properties.is_static, "Static");
        });
}
