mod components;
mod core;
mod ui;

use hecs::{Entity, World};
use macroquad::prelude::*;
use macroquad::ui::root_ui;

use components::*;
use core::*;
use ui::*;

const DEBUG_ENABLED: bool = false;
const WALL_BOUNCE: f32 = 0.8;
const WALL_FRICTION: f32 = 0.8;

fn render(world: &World) {
    for (transform, renderer) in world.query::<(&Transform, &Renderer)>().iter() {
        match renderer.shape {
            RenderShape::Circle { radius, colour } => {
                if renderer.selected {
                    draw_circle(
                        transform.position.x,
                        transform.position.y,
                        radius + 3.0,
                        SKYBLUE,
                    );
                    draw_circle(transform.position.x, transform.position.y, radius, colour);
                } else {
                    draw_circle(transform.position.x, transform.position.y, radius, colour);
                }
            }
            RenderShape::Marker { size } => {
                let x = transform.position.x;
                let y = transform.position.y;

                let thickness = 4.0;

                draw_rectangle(x - (size - thickness) / 2.0, y, size, thickness, RED);
                draw_rectangle(x, y - (size - thickness) / 2.0, thickness, size, RED);
            }
        }
    }
}

#[derive(Debug)]
struct CollisionInfo {
    normal: Vec2,
    position: Vec2,
    penetration: f32,
}

fn detect_collision(
    pos_a: Vec2,
    radius_a: f32,
    pos_b: Vec2,
    radius_b: f32,
) -> Option<CollisionInfo> {
    let dx = pos_b.x - pos_a.x;
    let dy = pos_b.y - pos_a.y;

    let distance = (dx * dx + dy * dy).sqrt();

    if distance > radius_a + radius_b {
        return None;
    }

    let penetration = radius_a + radius_b - distance;

    let normal = (pos_b - pos_a).normalize();
    let position = pos_a + radius_a * normal;

    Some(CollisionInfo {
        normal,
        position,
        penetration,
    })
}

fn handle_collisions(world: &mut World) {
    let mut objects = Vec::new();

    for (entity, transform, rigidbody, collider) in
        world.query_mut::<(Entity, &mut Transform, &mut Rigidbody, &Collider)>()
    {
        objects.push(entity);

        // Handle wall collisions with sides of window
        let ColliderShape::Circle { radius } = collider.shape;

        let pos = transform.position;
        let vel = rigidbody.velocity;

        let width = screen_width();
        let height = screen_height();

        if pos.x - radius < 0.0 {
            transform.position.x = radius;

            rigidbody.velocity.x = -vel.x * WALL_BOUNCE;
            rigidbody.velocity.y *= WALL_FRICTION;
        } else if pos.x + radius > width {
            transform.position.x = width - radius;

            rigidbody.velocity.x = -vel.x * WALL_BOUNCE;
            rigidbody.velocity.y *= WALL_FRICTION;
        } else if pos.y - radius < 0.0 {
            transform.position.y = radius;

            rigidbody.velocity.y = -vel.y * WALL_BOUNCE;
            rigidbody.velocity.x *= WALL_FRICTION;
        } else if pos.y + radius > height {
            transform.position.y = height - radius;

            rigidbody.velocity.y = -vel.y * WALL_BOUNCE;
            rigidbody.velocity.x *= WALL_FRICTION;
        }
    }

    for i in 0..objects.len() {
        for j in (i + 1)..objects.len() {
            let [a, b] = world
                .query_disjoint_mut::<(&mut Transform, &mut Rigidbody, &Collider), 2>([
                    objects[i], objects[j],
                ]);

            let (transform_a, rigidbody_a, collider_a) = a.unwrap();
            let (transform_b, rigidbody_b, collider_b) = b.unwrap();

            if let ColliderShape::Circle { radius: radius_a } = collider_a.shape
                && let ColliderShape::Circle { radius: radius_b } = collider_b.shape
            {
                if let Some(collision_info) = detect_collision(
                    transform_a.position,
                    radius_a,
                    transform_b.position,
                    radius_b,
                ) {
                    if DEBUG_ENABLED {
                        draw_line(
                            transform_a.position.x,
                            transform_a.position.y,
                            transform_b.position.x,
                            transform_b.position.y,
                            5.0,
                            BLUE,
                        );

                        draw_circle(
                            collision_info.position.x,
                            collision_info.position.y,
                            5.0,
                            GREEN,
                        );

                        println!("{:?}", collision_info);
                    }

                    let relative_vel =
                        (rigidbody_b.velocity - rigidbody_a.velocity).dot(collision_info.normal);

                    if relative_vel > 0.0 {
                        // Objects are moving apart
                        // return;
                    }

                    let inverse_mass_a = 1.0 / rigidbody_a.mass;
                    let inverse_mass_b = 1.0 / rigidbody_b.mass;

                    if !rigidbody_a.is_static {
                        transform_a.position -=
                            collision_info.normal * collision_info.penetration / 2.0;
                    }

                    if !rigidbody_b.is_static {
                        transform_b.position +=
                            collision_info.normal * collision_info.penetration / 2.0;
                    }

                    let bounce: f32 = 1.0; // TODO: Make into property

                    let impulse = (-(1.0 + bounce) * relative_vel)
                        / (inverse_mass_a + inverse_mass_b)
                        * collision_info.normal;

                    rigidbody_a.velocity -= impulse * inverse_mass_a;
                    rigidbody_b.velocity += impulse * inverse_mass_b;
                }
            }
        }
    }
}

fn handle_springs(spring: &Spring, rigidbody: &mut Rigidbody, transform: &Transform) {
    let force = spring.k_constant * spring.origin.distance(transform.position);
    let normal = (spring.origin - transform.position).normalize();

    rigidbody.force(force * normal);
}

fn simulate(world: &mut World, properties: &WorldProperties) {
    for (spring, transform, rigidbody) in world.query_mut::<(&Spring, &Transform, &mut Rigidbody)>()
    {
        handle_springs(spring, rigidbody, transform);
    }

    for (transform, rigidbody) in world.query_mut::<(&mut Transform, &mut Rigidbody)>() {
        let acceleration = properties.gravity;
        rigidbody.velocity.y += acceleration * get_frame_time();

        if !rigidbody.is_static {
            transform.position += rigidbody.velocity * properties.sim_speed;
        } else {
            rigidbody.velocity = Vec2::ZERO;
        }
    }
}

#[macroquad::main("MyGame")]
async fn main() {
    let mut world = World::new();

    let mut input_state = InputState {
        selected_obj: None,
        world_properties: WorldProperties::new(),
        new_object_properties: NewObjectProperties::new(),
        choosing_vel: false,
        spawn_pos: Vec2::ZERO,
    };

    let mut panel_selected_state = PanelSelectedState {
        selected_component: Component::Transform,
    };

    loop {
        clear_background(LIGHTGRAY);

        render(&world);

        root_ui().label(vec2(25.0, 25.0), &format!("FPS: {}", get_fps()));

        handle_input(&mut world, &mut input_state);

        if input_state.choosing_vel {
            draw_line(
                input_state.spawn_pos.x,
                input_state.spawn_pos.y,
                mouse_position().0,
                mouse_position().1,
                5.0,
                BLACK,
            );
        }

        egui_macroquad::ui(|ctx| {
            panel_new::draw(ctx, &mut input_state.new_object_properties);
            panel_world_props::draw(ctx, &mut world, &mut input_state.world_properties);
            panel_selected::draw(
                ctx,
                &mut world,
                input_state.selected_obj,
                &mut panel_selected_state,
            );
        });

        egui_macroquad::draw();

        if input_state.world_properties.halted {
            root_ui().label(vec2(25.0, 45.0), "SIM HALTED");

            next_frame().await;
            continue;
        }

        handle_collisions(&mut world);
        simulate(&mut world, &mut input_state.world_properties);

        next_frame().await
    }
}
