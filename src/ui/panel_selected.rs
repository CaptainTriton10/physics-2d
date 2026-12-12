use egui_macroquad::egui::{self, Context, Separator, Ui};
use macroquad::prelude::Vec2;

use crate::{components::*, render};

fn separator(ui: &mut Ui) {
    ui.add_space(10.0);
    ui.separator();
    ui.add_space(10.0);
}

fn vec2_input(ui: &mut Ui, value: &mut Vec2, label: &str) {
    ui.horizontal(|ui| {
        ui.label(label);

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add(egui::widgets::DragValue::new(&mut value.x));
            ui.add(egui::widgets::DragValue::new(&mut value.y));
        });
    });
}

fn f32_input(ui: &mut Ui, value: &mut f32, label: &str) {
    ui.horizontal(|ui| {
        ui.label(label);

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add(egui::widgets::DragValue::new(value));
        });
    });
}

fn bool_input(ui: &mut Ui, value: &mut bool, label: &str) {
    ui.horizontal(|ui| {
        ui.label(label);

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.checkbox(value, "");
        });
    });
}

fn transform_panel(ui: &mut Ui, transform: &mut Transform) {
    ui.heading("Transform");
    ui.add_space(10.0);

    vec2_input(ui, &mut transform.position, "Position");
}

fn rigidbody_panel(ui: &mut Ui, rigidbody: &mut Rigidbody) {
    ui.heading("Rigidbody");
    ui.add_space(10.0);

    vec2_input(ui, &mut rigidbody.velocity, "Velocity");
    f32_input(ui, &mut rigidbody.mass, "Mass");
    bool_input(ui, &mut rigidbody.is_static, "Static");
}

fn shape_panel(ui: &mut Ui, collider: &mut Collider, renderer: &mut Renderer) {
    ui.heading("Shape");
    ui.add_space(10.0);

    if let Shape::Circle {
        radius: collider_radius,
    } = &mut collider.shape
    {
        let mut new_radius = *collider_radius;
        f32_input(ui, &mut new_radius, "Radius");

        if let Shape::Circle {
            radius: renderer_radius,
        } = &mut renderer.shape
        {
            *renderer_radius = new_radius;
            *collider_radius = new_radius;
        }
    }
}

pub fn draw(ctx: &Context, selected_entity: Option<hecs::Entity>, world: &mut hecs::World) {
    egui::Window::new("Selected Object")
        .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-10.0, 270.0))
        .default_width(200.0)
        .show(ctx, |ui| {
            if let Some(entity) = selected_entity {
                let object = world.entity(entity).unwrap();

                if let mut transform = object.query::<&mut Transform>().get().unwrap() {
                    transform_panel(ui, &mut transform);
                    separator(ui);
                }

                if let mut rigidbody = object.query::<&mut Rigidbody>().get().unwrap() {
                    rigidbody_panel(ui, &mut rigidbody);
                    separator(ui);
                }

                if let mut collider = object.query::<&mut Collider>().get().unwrap() {
                    if let mut renderer = object.query::<&mut Renderer>().get().unwrap() {
                        shape_panel(ui, collider, renderer);
                    }
                }
            }
        });
}
