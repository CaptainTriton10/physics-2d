#![allow(warnings)]

use hecs::World;
use macroquad::prelude::*;
use macroquad::rand;

const GRAVITY: f32 = 10.0;
const SIM_SPEED: f32 = 1.0;


#[derive(Copy, Clone, Debug)]
enum Shape {
    Circle { radius: f32 },
}

#[derive(Copy, Clone, Debug)]
struct Transform {
    position: Vec2,
}

#[derive(Copy, Clone, Debug)]
struct Renderer {
    shape: Shape,
}

#[derive(Copy, Clone, Debug)]
struct Rigidbody {
    velocity: Vec2,
    mass: f32,
    is_static: bool
}

#[derive(Copy, Clone, Debug)]
struct Collider {
    shape: Shape,
}

impl Rigidbody {
    fn new(mass: f32) -> Self {
        Self {
            velocity: Vec2::ZERO,
            mass: mass,
            is_static: false
        }
    }

    fn new_static() -> Self {
        Self {
            velocity: Vec2::ZERO,
            mass: 0.0,
            is_static: true
        }
    }

    fn new_with_vel(mass: f32, velocity: Vec2) -> Self {
        Self {
            velocity: velocity,
            mass: mass,
            is_static: false
        }
    }

    fn force(&mut self, magnitude: f32) {
        self.velocity += magnitude / self.mass * get_frame_time();
    }
}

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

fn handle_collisions(world: &mut World) {
    let mut objects = Vec::new();

    for (entity, _, _, _) in world.query::<(hecs::Entity, &Transform, &Rigidbody, &Collider)>().iter() {
        objects.push(entity);
    }

    for i in 0..objects.len() {
        for j in (i+1)..objects.len() {
            let [a, b] = world.query_disjoint_mut::<
                (&mut Transform, &mut Rigidbody, &Collider), 2>([objects[i], objects[j]]);

            let (mut transform_a, mut rigidbody_a, collider_a) = a.unwrap();
            let (mut transform_b, mut rigidbody_b, collider_b) = b.unwrap();

            if let Shape::Circle { radius: radius_a } = collider_a.shape && 
               let Shape::Circle { radius: radius_b } = collider_b.shape {
                if let Some(collision_info) = detect_collision(
                    transform_a.position,
                    radius_a,
                    transform_b.position,
                    radius_b
                ) {
                    draw_line(transform_a.position.x, 
                              transform_a.position.y, 
                              transform_b.position.x, 
                              transform_b.position.y, 
                              5.0, BLUE);

                    draw_circle(collision_info.position.x, collision_info.position.y, 5.0, GREEN);

                    println!("{:?}", collision_info);

                    let vel_a = collision_info.normal * rigidbody_a.velocity;
                    let vel_b = collision_info.normal * rigidbody_b.velocity;

                    // rigidbody_a.velocity -= collision_info.normal * rigidbody_b.velocity;
                    // rigidbody_b.velocity += collision_info.normal * rigidbody_a.velocity;
                    transform_a.position -= collision_info.normal * collision_info.penetration / 2.1;
                    transform_b.position += collision_info.normal * collision_info.penetration / 2.1;

                    rigidbody_a.velocity = ((rigidbody_a.mass - rigidbody_b.mass) * vel_a + 2.0 * (rigidbody_b.mass * vel_b)) / (rigidbody_a.mass + rigidbody_b.mass);
                    rigidbody_b.velocity = ((rigidbody_b.mass - rigidbody_a.mass) * vel_b + 2.0 * (rigidbody_a.mass * vel_a)) / (rigidbody_a.mass + rigidbody_b.mass);

                }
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

    world.spawn((
        Transform {
            position: Vec2 { x: 300.0, y: 200.0 }
        },
        Renderer {
            shape: Shape::Circle { radius: 25.0 }
        },
        Rigidbody::new_with_vel(10.0, Vec2 { x: 5.0, y: 0.0}),
        Collider {
            shape: Shape::Circle { radius: 25.0 }
        }
    ));

    world.spawn((
        Transform {
            position: Vec2 { x: 600.0, y: 200.0 }
        },
        Renderer {
            shape: Shape::Circle { radius: 25.0 }
        },
        Rigidbody::new_with_vel(10.0, Vec2 { x: -7.0, y: -1.0}),
        Collider {
            shape: Shape::Circle { radius: 25.0 }
        }
    ));

    world.spawn((
        Transform {
            position: Vec2 { x: 400.0, y: 600.0 }
        },
        Renderer {
            shape: Shape::Circle { radius: 100.0 }
        },
        Rigidbody::new_static(),
        Collider {
            shape: Shape::Circle { radius: 100.0 }
        }
    ));

    // let mut rng = rand::rng();

    loop {
        clear_background(BLACK);

        render(&world);

        if is_key_pressed(KeyCode::Space) {
            let (mx, my) = mouse_position();
            world.spawn((
                Transform {
                    position: Vec2 { x: mx, y: my }
                },
                Renderer {
                    shape: Shape::Circle { radius: 25.0 }
                },
                Rigidbody::new_with_vel(10.0, Vec2 { x: 0.0, y: -5.0}),
                Collider {
                    shape: Shape::Circle { radius: 25.0 }
                }
            ));
        }
        
        handle_collisions(&mut world);
        simulate(&mut world);

        next_frame().await
    }
}
