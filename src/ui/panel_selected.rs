use egui_macroquad::egui::{self, Context, Ui};
use macroquad::color::{Color, RED, colors};
use macroquad::{math::vec2, prelude::Vec2};

use crate::components::*;

#[derive(PartialEq)]
pub enum Component {
    Transform,
    Rigidbody,
    Collider,
    Renderer,
    Spring,
}

pub struct PanelSelectedState {
    pub selected_component: Component,
}

fn separator(ui: &mut Ui) {
    ui.add_space(10.0);
    ui.separator();
    ui.add_space(10.0);
}

fn colour_input(ui: &mut Ui, colour: &mut Color, label: &str) {
    ui.horizontal(|ui| {
        ui.label(label);

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            egui::ComboBox::from_id_salt(label)
                .selected_text(match *colour {
                    colors::RED => "Red",
                    colors::BLUE => "Blue",
                    colors::GREEN => "Green",
                    colors::YELLOW => "Yellow",
                    _ => "Unknown",
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(colour, colors::RED, "Red");
                    ui.selectable_value(colour, colors::BLUE, "Blue");
                    ui.selectable_value(colour, colors::GREEN, "Green");
                    ui.selectable_value(colour, colors::YELLOW, "Yellow");
                });
        });
    });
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

fn f32_input_limited(ui: &mut Ui, value: &mut f32, label: &str, min: f32, max: f32) {
    ui.horizontal(|ui| {
        ui.label(label);

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add(egui::widgets::Slider::new(value, min..=max));
        })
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

fn transform_panel(ui: &mut Ui, transform: &mut Transform) -> bool {
    let mut remove = false;

    ui.horizontal(|ui| {
        ui.heading("Transform");
        if ui.button("×").clicked() {
            remove = true;
        }
    });

    ui.add_space(10.0);

    vec2_input(ui, &mut transform.position, "Position");

    remove
}

fn rigidbody_panel(ui: &mut Ui, rigidbody: &mut Rigidbody) -> bool {
    let mut remove = false;

    ui.horizontal(|ui| {
        ui.heading("Rigidbody");
        if ui.button("×").clicked() {
            remove = true;
        }
    });

    ui.add_space(10.0);

    vec2_input(ui, &mut rigidbody.velocity, "Velocity");
    f32_input(ui, &mut rigidbody.mass, "Mass");
    bool_input(ui, &mut rigidbody.is_static, "Static");

    remove
}

fn renderer_panel(ui: &mut Ui, renderer: &mut Renderer) -> bool {
    let mut remove = false;

    ui.horizontal(|ui| {
        ui.heading("Renderer");
        if ui.button("×").clicked() {
            remove = true;
        }
    });

    ui.add_space(10.0);

    ui.horizontal(|ui| {
        ui.label("Type");

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            egui::ComboBox::from_id_salt("renderer_shape_select")
                .selected_text(match renderer.shape {
                    RenderShape::Circle {
                        radius: _,
                        colour: _,
                    } => "Circle",
                    RenderShape::Marker { size: _ } => "Marker",
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut renderer.shape,
                        RenderShape::Circle {
                            radius: 25.0,
                            colour: colors::RED,
                        },
                        "Circle",
                    );
                    ui.selectable_value(
                        &mut renderer.shape,
                        RenderShape::Marker { size: 25.0 },
                        "Marker",
                    );
                });
        });
    });

    if let RenderShape::Circle { radius, colour } = &mut renderer.shape {
        f32_input(ui, &mut *radius, "Radius");
        colour_input(ui, colour, "Colour");
    } else if let RenderShape::Marker { size } = &mut renderer.shape {
        f32_input(ui, &mut *size, "Size");
    }

    remove
}

fn collider_panel(ui: &mut Ui, collider: &mut Collider) -> bool {
    let mut remove = false;

    ui.horizontal(|ui| {
        ui.heading("Collider");
        if ui.button("×").clicked() {
            remove = true;
        }
    });

    ui.add_space(10.0);

    let ColliderShape::Circle { radius } = &mut collider.shape;
    f32_input(ui, &mut *radius, "Radius");

    remove
}

fn spring_panel(ui: &mut Ui, spring: &mut Spring) -> bool {
    let mut remove = false;

    ui.horizontal(|ui| {
        ui.heading("Spring");
        if ui.button("×").clicked() {
            remove = true;
        }
    });

    ui.heading("Spring");
    ui.add_space(10.0);

    vec2_input(ui, &mut spring.origin, "Origin");
    f32_input_limited(ui, &mut spring.k_constant, "Strength", 0.0, 0.25);

    remove
}

pub fn draw(
    ctx: &Context,
    world: &mut hecs::World,
    selected_entity: Option<hecs::Entity>,
    state: &mut PanelSelectedState,
) {
    egui::Window::new("Selected Object")
        .anchor(egui::Align2::LEFT_BOTTOM, egui::vec2(10.0, -10.0))
        .default_width(250.0)
        .show(ctx, |ui| {
            if let Some(entity) = selected_entity {
                if let Ok(mut transform) = world.query_one_mut::<&mut Transform>(entity) {
                    if transform_panel(ui, &mut transform) {
                        let _ = world.remove_one::<Transform>(entity);
                    }

                    separator(ui);
                }

                if let Ok(mut rigidbody) = world.query_one_mut::<&mut Rigidbody>(entity) {
                    if rigidbody_panel(ui, &mut rigidbody) {
                        let _ = world.remove_one::<Rigidbody>(entity);
                    }

                    separator(ui);
                }

                if let Ok(mut collider) = world.query_one_mut::<&mut Collider>(entity) {
                    if collider_panel(ui, &mut collider) {
                        let _ = world.remove_one::<Collider>(entity);
                    }

                    separator(ui);
                }

                if let Ok(mut renderer) = world.query_one_mut::<&mut Renderer>(entity) {
                    if renderer_panel(ui, &mut renderer) {
                        let _ = world.remove_one::<Renderer>(entity);
                    }

                    separator(ui);
                }

                if let Ok(mut spring) = world.query_one_mut::<&mut Spring>(entity) {
                    if spring_panel(ui, &mut spring) {
                        let _ = world.remove_one::<Spring>(entity);
                    }

                    separator(ui);
                }

                ui.horizontal(|ui| {
                    egui::ComboBox::from_id_salt("component_selector")
                        .selected_text(match state.selected_component {
                            Component::Transform => "Transform",
                            Component::Rigidbody => "Rigidbody",
                            Component::Collider => "Collider",
                            Component::Renderer => "Renderer",
                            Component::Spring => "Spring",
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut state.selected_component,
                                Component::Transform,
                                "Transform",
                            );
                            ui.selectable_value(
                                &mut state.selected_component,
                                Component::Rigidbody,
                                "Rigidbody",
                            );
                            ui.selectable_value(
                                &mut state.selected_component,
                                Component::Collider,
                                "Collider",
                            );
                            ui.selectable_value(
                                &mut state.selected_component,
                                Component::Renderer,
                                "Renderer",
                            );
                            ui.selectable_value(
                                &mut state.selected_component,
                                Component::Spring,
                                "Spring",
                            );
                        });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Add Component").clicked() {
                            match state.selected_component {
                                Component::Transform => {
                                    let _ =
                                        world.insert_one(entity, Transform::new(vec2(0.0, 0.0)));
                                }

                                Component::Spring => {
                                    let _ =
                                        world.insert_one(entity, Spring::new(vec2(0.0, 0.0), 0.05));
                                }

                                Component::Rigidbody => {
                                    let _ = world.insert_one(entity, Rigidbody::new(5.0));
                                }

                                Component::Collider => {
                                    let _ = world.insert_one(
                                        entity,
                                        Collider::new(ColliderShape::Circle { radius: 25.0 }),
                                    );
                                }
                                Component::Renderer => {
                                    let _ = world.insert_one(
                                        entity,
                                        Renderer::new(RenderShape::Circle {
                                            radius: 25.0,
                                            colour: RED,
                                        }),
                                    );
                                }
                            }
                        }
                    })
                });
            }
        });
}
