use hecs::World;
use macroquad::prelude::*;

const GRAVITY: f32 = 10.0;
const BOUNCINESS: f32 = 0.75;

enum Shape {
    Circle { radius: f32 },
}

struct Transform {
    position: Vec2,
}

struct Renderer {
    shape: Shape,
}

struct Rigidbody {
    velocity: Vec2,
    mass: f32,
}

struct Collider {
    shape: Shape,
}

impl Rigidbody {
    fn new(mass: f32) -> Self {
        Self {
            velocity: Vec2::ZERO,
            mass: mass,
        }
    }
}

fn render(world: &World) {
    for (transform, renderer) in world.query::<(&Transform, &Renderer)>().iter() {
        match renderer.shape {
            Shape::Circle { radius } => {
                draw_circle(transform.position.x, transform.position.y, radius, RED)
            }
        }
    }
}

fn handle_collisions(world: &mut World) {
    for (transform, rigidbody, collider) in
        world.query_mut::<(&mut Transform, &mut Rigidbody, &Collider)>()
    {
        match collider.shape {
            Shape::Circle { radius } => {
                if transform.position.y + radius >= screen_height() {
                    println!("Bottom");
                    rigidbody.velocity.y = -rigidbody.velocity.y * BOUNCINESS;
                } else if transform.position.y + radius <= 0.0 {
                    println!("Top");
                    rigidbody.velocity.y = -rigidbody.velocity.y * BOUNCINESS;
                }

                if transform.position.x + radius >= screen_width() {
                    println!("Right");
                    rigidbody.velocity.x = -rigidbody.velocity.x * BOUNCINESS;
                } else if transform.position.x + radius <= 0.0 {
                    println!("Left");
                    rigidbody.velocity.x = -rigidbody.velocity.x * BOUNCINESS;
                }
            }
        }
    }
}

fn simulate(world: &mut World) {
    for (transform, rigidbody) in world.query_mut::<(&mut Transform, &mut Rigidbody)>() {
        let acceleration = GRAVITY;
        rigidbody.velocity.y += acceleration * get_frame_time();

        transform.position += rigidbody.velocity;
    }
}

#[macroquad::main("MyGame")]
async fn main() {
    let mut world = World::new();

    world.spawn((
        Transform {
            position: Vec2 { x: 200.0, y: 200.0 },
        },
        Renderer {
            shape: Shape::Circle { radius: 25.0 },
        },
        Rigidbody::new(50.0),
        Collider {
            shape: Shape::Circle { radius: 25.0 },
        },
    ));

    world.spawn((
        Transform {
            position: Vec2 { x: 500.0, y: 200.0 },
        },
        Renderer {
            shape: Shape::Circle { radius: 50.0 },
        },
        Rigidbody::new(10.0),
        Collider {
            shape: Shape::Circle { radius: 50.0 },
        },
    ));

    loop {
        clear_background(BLACK);

        handle_collisions(&mut world);
        simulate(&mut world);

        render(&world);

        next_frame().await
    }
}
