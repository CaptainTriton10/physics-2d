use macroquad::color::*;
use macroquad::input::*;
use macroquad::prelude::Vec2;

use crate::components::*;
use crate::ui::NewObjectProperties;

const PUSH_STRENGTH: f32 = 40.0;

pub struct InputState {
    pub selected_obj: Option<hecs::Entity>,
    pub world_properties: WorldProperties,
    pub new_object_properties: NewObjectProperties,
    pub choosing_vel: bool,
    pub spawn_pos: Vec2,
}

fn get_mouse_over_entity(world: &hecs::World) -> Option<hecs::Entity> {
    for (entity, renderer, transform) in world
        .query::<(hecs::Entity, &Renderer, &Transform)>()
        .iter()
    {
        let mouse_pos = Vec2::from(mouse_position());
        let distance = transform.position.distance(mouse_pos);

        match renderer.shape {
            RenderShape::Circle { radius, colour: _ } => {
                if distance <= radius {
                    return Some(entity);
                }
            }
            _ => {}
        }
    }

    None
}

pub fn handle_input(world: &mut hecs::World, state: &mut InputState) {
    if is_key_down(KeyCode::LeftControl) && is_mouse_button_pressed(MouseButton::Left) {
        let mouse_pos = Vec2::from(mouse_position());

        for (transform, rigidbody) in world.query_mut::<(&Transform, &mut Rigidbody)>() {
            let inverse_distance = PUSH_STRENGTH / (transform.position.distance(mouse_pos) + 1.0);
            let normal: Vec2 = transform.position - mouse_pos;

            rigidbody.force(inverse_distance * normal);
        }
    }

    if is_mouse_button_pressed(MouseButton::Right) {
        if let Some(selected_entity) = get_mouse_over_entity(&world) {
            for (entity, renderer) in world.query_mut::<(hecs::Entity, &mut Renderer)>() {
                if entity == selected_entity {
                    renderer.selected = true;
                } else {
                    renderer.selected = false;
                }
            }

            state.selected_obj = Some(selected_entity);
        } else {
            for renderer in world.query_mut::<&mut Renderer>() {
                renderer.selected = false;
            }

            state.selected_obj = None;
        }
    }

    if is_key_pressed(KeyCode::P) {
        state.world_properties.halted = !state.world_properties.halted;
    }

    if is_key_down(KeyCode::Space) {
        if !state.choosing_vel {
            state.spawn_pos = Vec2::from(mouse_position());
            state.choosing_vel = true;
        }
    }

    if is_key_down(KeyCode::LeftControl) && is_key_pressed(KeyCode::R) {
        println!(
            "World clearing: {} entities to be removed.\n",
            world.iter().count()
        );
        world.clear();
    }

    if !is_key_down(KeyCode::Space) && state.choosing_vel {
        let vel_pos = Vec2::from(mouse_position());

        let velocity = (vel_pos - state.spawn_pos) / 18.0;

        world.spawn((
            Transform::new(state.spawn_pos),
            Renderer::new(RenderShape::Circle {
                radius: state.new_object_properties.radius,
                colour: RED,
            }),
            Rigidbody {
                velocity: velocity,
                mass: state.new_object_properties.mass,
                is_static: state.new_object_properties.is_static,
            },
            Collider::new(ColliderShape::Circle {
                radius: state.new_object_properties.radius,
            }),
        ));

        state.choosing_vel = false;
    }
}
