#![allow(warnings)]

mod components;

use hecs::World;
use macroquad::prelude::*;
use macroquad::ui::{root_ui, widgets};
use macroquad::rand;

use components::*;

const GRAVITY: f32 = 10.0;
const SIM_SPEED: f32 = 1.0;
const DEBUG_ENABLED: bool = false;

fn render(world: &World) {
    for (transform, renderer) in world.query::<(&Transform, &Renderer)>().iter() {
        match renderer.shape {
            Shape::Circle { radius } => {
                draw_circle(transform.position.x, transform.position.y, radius, RED);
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

fn detect_collision(pos_a: Vec2, radius_a: f32, pos_b: Vec2, radius_b: f32) -> Option<CollisionInfo> {
    let dx = pos_b.x - pos_a.x;
    let dy = pos_b.y - pos_a.y;

    let distance = (dx * dx + dy * dy).sqrt();

    if distance > radius_a + radius_b { return None; }

    let penetration = radius_a + radius_b - distance;

    let normal = (pos_b - pos_a).normalize();
    let position = pos_a + radius_a * normal;

    Some(CollisionInfo {
        normal,
        position,
        penetration
    })
}

fn detect_wall_collision(pos: Vec2, radius: f32) -> Option<CollisionInfo> {
    /* TODO: Possible issue if the ball hits the corner, as it could get stuck.
       Would probably have to check each probability and calculate the normal
       from the corner.
    */

    let width = screen_width();
    let height = screen_height();

    if pos.x - radius < 0.0 {
        Some(CollisionInfo {
            normal: vec2(1.0, 0.0),
            position: vec2(0.0, pos.y),
            penetration: (pos.x - radius).abs(),
        })
    } else if pos.x + radius > width {
        Some(CollisionInfo {
            normal: vec2(-1.0, 0.0),
            position: vec2(width, pos.y),
            penetration: (width - pos.x - radius).abs(),
        })
    } else if pos.y - radius < 0.0 {
        Some(CollisionInfo {
            normal: vec2(0.0, 1.0),
            position: vec2(pos.x, 0.0),
            penetration: (pos.y - radius).abs(),
        })
    } else if pos.y + radius > height {
        Some(CollisionInfo {
            normal: vec2(0.0, -1.0),
            position: vec2(pos.x, height),
            penetration: (height - pos.y - radius).abs(),
        })
    } else {
        None
    }
}

fn handle_collisions(world: &mut World) {
    let mut objects = Vec::new();

    for (entity, transform, rigidbody, collider) in world.query_mut::<(hecs::Entity, &mut Transform, &mut Rigidbody, &Collider)>() {
        objects.push(entity);

        if let Shape::Circle { radius } = collider.shape {
            // println!("{:?} {:?}", transform.position, radius_a);
    
            if let Some(collision_info) = detect_wall_collision(
                transform.position,
                radius
            ) {
                println!("\nBefore: {:?} {:?}", transform.position, rigidbody.velocity);
                println!("{:?}", collision_info);
                
                transform.position += collision_info.normal * collision_info.penetration * 1.05;
                
                rigidbody.velocity += rigidbody.velocity * 2.0 * collision_info.normal;

                println!("After: {:?} {:?}", transform.position, rigidbody.velocity);
            }
        }
    }

    for i in 0..objects.len() {
        for j in (i+1)..objects.len() {
            let [a, b] = world.query_disjoint_mut::<
                (&mut Transform, &mut Rigidbody, &Collider), 2>([objects[i], objects[j]]);

            let (mut transform_a, mut rigidbody_a, collider_a) = a.unwrap();
            let (mut transform_b, mut rigidbody_b, collider_b) = b.unwrap();

            if let Shape::Circle { radius: radius_a } = collider_a.shape && 
               let Shape::Circle { radius: radius_b } = collider_b.shape {
                // if let Some(collision_info) = detect_collision(
                //     transform_a.position,
                //     radius_a,
                //     transform_b.position,
                //     radius_b
                // ) {
                //     if DEBUG_ENABLED {
                //         draw_line(transform_a.position.x, 
                //                   transform_a.position.y, 
                //                   transform_b.position.x, 
                //                   transform_b.position.y, 
                //                   5.0, BLUE);
    
                //         draw_circle(collision_info.position.x, collision_info.position.y, 5.0, GREEN);
    
                //         println!("{:?}", collision_info);
                //     }

                //     let vel_a = collision_info.normal * rigidbody_a.velocity;
                //     let vel_b = collision_info.normal * rigidbody_b.velocity;

                //     let mass_ratio_a = rigidbody_a.mass / rigidbody_b.mass;
                //     let mass_ratio_b = 1.0 / mass_ratio_a;

                //     transform_a.position -= collision_info.normal * collision_info.penetration / 2.1;
                //     transform_b.position += collision_info.normal * collision_info.penetration / 2.1;

                //     rigidbody_a.velocity = ((rigidbody_a.mass - rigidbody_b.mass) * vel_a + 2.0 * (rigidbody_b.mass * vel_b)) / (rigidbody_a.mass + rigidbody_b.mass);
                //     rigidbody_b.velocity = ((rigidbody_b.mass - rigidbody_a.mass) * vel_b + 2.0 * (rigidbody_a.mass * vel_a)) / (rigidbody_a.mass + rigidbody_b.mass);

                //     debug_print_value(&transform_a.position);
                //     debug_print_value(&transform_b.position);
                //     println!();
                // }
            } 
        }
    }
}

fn simulate(world: &mut World) {
    for (transform, rigidbody) in world.query_mut::<(&mut Transform, &mut Rigidbody)>() {
        let acceleration = GRAVITY;
        rigidbody.velocity.y += acceleration * get_frame_time();

        if !rigidbody.is_static {
            transform.position += rigidbody.velocity * SIM_SPEED;
        }
    }
}

#[macroquad::main("MyGame")]
async fn main() {
    let mut world = World::new();
    let mut halted = false;
    
    let mut spawn_pos = Vec2::ZERO;
    
    let mut choosing_vel = false;

    loop {
        clear_background(LIGHTGRAY);
        
        render(&world);

        root_ui().label(vec2(25.0, 25.0), &format!("FPS: {}", get_fps()));

        if is_key_pressed(KeyCode::P) {
            halted = !halted;
        }
        
        if is_key_down(KeyCode::Space) {
            if !choosing_vel {
                spawn_pos = Vec2::from(mouse_position());
                choosing_vel = true;
            } 
        }

        if !is_key_down(KeyCode::Space) && choosing_vel {
            let vel_pos = Vec2::from(mouse_position());
            
            let velocity = (vel_pos - spawn_pos) / 18.0;
            
            world.spawn((
                Transform::new(spawn_pos),
                Renderer::new(Shape::Circle { radius: 25.0 }),
                Rigidbody::new_with_vel(5.0, velocity),
                Collider::new(Shape::Circle { radius: 25.0 })
            ));

            choosing_vel = false;
        }

        if choosing_vel {
            draw_line(spawn_pos.x, spawn_pos.y, mouse_position().0, mouse_position().1, 5.0, BLACK);
        }
        
        if halted { 
            root_ui().label(vec2(25.0, 45.0), "SIM HALTED");

            next_frame().await;
            continue; 
        }
        
        handle_collisions(&mut world);
        simulate(&mut world);

        next_frame().await
    }
}
