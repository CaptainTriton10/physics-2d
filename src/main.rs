mod components;
mod ui;

use hecs::{Entity, World};
use macroquad::prelude::*;
use macroquad::ui::root_ui;

use components::*;
use ui::*;

const DEBUG_ENABLED: bool = false;
const WALL_BOUNCE: f32 = 0.8;
const WALL_FRICTION: f32 = 0.8;
const PUSH_STRENGTH: f32 = 40.0;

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

fn get_mouse_over_entity(world: &World) -> Option<Entity> {
    for (entity, renderer, transform) in world.query::<(Entity, &Renderer, &Transform)>().iter() {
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

#[macroquad::main("MyGame")]
async fn main() {
    let mut world = World::new();
    let mut world_properties = WorldProperties::new();
    let mut new_object_properties = NewObjectProperties::new();

    let mut selected_obj: Option<Entity> = None;

    let mut selected_new_comp = Components::Transform;

    let mut spawn_pos = Vec2::ZERO;

    let mut choosing_vel = false;

    loop {
        clear_background(LIGHTGRAY);

        render(&world);

        root_ui().label(vec2(25.0, 25.0), &format!("FPS: {}", get_fps()));

        if is_key_down(KeyCode::LeftControl) && is_mouse_button_pressed(MouseButton::Left) {
            let mouse_pos = Vec2::from(mouse_position());

            for (transform, rigidbody) in world.query_mut::<(&Transform, &mut Rigidbody)>() {
                let inverse_distance =
                    PUSH_STRENGTH / (transform.position.distance(mouse_pos) + 1.0);
                let normal: Vec2 = transform.position - mouse_pos;

                rigidbody.force(inverse_distance * normal);
            }
        }

        if is_mouse_button_pressed(MouseButton::Right) {
            if let Some(selected_entity) = get_mouse_over_entity(&world) {
                for (entity, renderer) in world.query_mut::<(Entity, &mut Renderer)>() {
                    if entity == selected_entity {
                        renderer.selected = true;
                    } else {
                        renderer.selected = false;
                    }
                }

                selected_obj = Some(selected_entity);
            } else {
                for renderer in world.query_mut::<&mut Renderer>() {
                    renderer.selected = false;
                }

                selected_obj = None;
            }
        }

        if is_key_pressed(KeyCode::P) {
            world_properties.halted = !world_properties.halted;
        }

        if is_key_down(KeyCode::Space) {
            if !choosing_vel {
                spawn_pos = Vec2::from(mouse_position());
                choosing_vel = true;
            }
        }

        if is_key_down(KeyCode::LeftControl) && is_key_pressed(KeyCode::R) {
            println!(
                "World clearing: {} entities to be removed.\n",
                world.iter().count()
            );
            world.clear();
        }

        if !is_key_down(KeyCode::Space) && choosing_vel {
            let vel_pos = Vec2::from(mouse_position());

            let velocity = (vel_pos - spawn_pos) / 18.0;

            world.spawn((
                Transform::new(spawn_pos),
                Renderer::new(RenderShape::Circle {
                    radius: new_object_properties.radius,
                    colour: RED,
                }),
                Rigidbody {
                    velocity: velocity,
                    mass: new_object_properties.mass,
                    is_static: new_object_properties.is_static,
                },
                Collider::new(ColliderShape::Circle {
                    radius: new_object_properties.radius,
                }),
            ));

            choosing_vel = false;
        }

        if choosing_vel {
            draw_line(
                spawn_pos.x,
                spawn_pos.y,
                mouse_position().0,
                mouse_position().1,
                5.0,
                BLACK,
            );
        }

        egui_macroquad::ui(|ctx| {
            panel_new::draw(ctx, &mut new_object_properties);
            panel_world_props::draw(ctx, &mut world, &mut world_properties);
            panel_selected::draw(ctx, &selected_obj, &mut world, &mut selected_new_comp);
        });

        egui_macroquad::draw();

        if world_properties.halted {
            root_ui().label(vec2(25.0, 45.0), "SIM HALTED");

            next_frame().await;
            continue;
        }

        handle_collisions(&mut world);
        simulate(&mut world, &mut world_properties);

        next_frame().await
    }
}
