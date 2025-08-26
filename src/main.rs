use std::cmp::min;

use bevy::{
    color::Color, math::bounding::{Aabb2d, BoundingCircle, BoundingVolume, IntersectsVolume}, prelude::*
};

const PADDLE_WIDTH: f32 = 100.0;
const PADDLE_HEIGHT: f32 = 20.0;
const BALL_RADIUS: f32 = 10.0;
const BALL_SPEED: f32 = 400.0;
const PADDLE_SPEED: f32 = 300.0;
const BALL_DIRECTION: Vec2 = Vec2::new(0.2, 0.8);
const ARENA_WIDTH: f32 = 500.0;
const ARENA_HEIGHT: f32 = 320.0;
const WALL_THICKNESS: f32 = 5.0;
const PADDLE_OFFSET: f32 = 10.0;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(FixedUpdate, (velocity_system,user_paddle_system, ai_paddle_system, collision_system).chain())
        .run();

    println!("Hello, world!");
}

#[derive(Component, Default)]
struct Collider;

#[derive(Component)]
struct Player1Paddle;

#[derive(Component)]
struct Player2Paddle;

#[derive(Component)]
struct Ball;

#[derive(Component, Deref, DerefMut)]
struct Velocity(Vec2);


#[derive(Component)]
#[require(Collider)]
struct Wall;





fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    window: Single<&Window>,
) {
    // Initialize centered, non-window-filling viewport
    commands.spawn(Camera2d);

    let height = window.resolution.physical_height() as f32;
    let half_height = height / 2.0;

    println!("height: {}", height);
    println!("half_height: {}", half_height);


    // User paddle with Score component
    commands.spawn((
        Sprite::from_color(Color::srgb(1.0, 0.0, 0.0), Vec2::ONE),
        Transform {
            translation: Vec2::new(0.0, -ARENA_HEIGHT + PADDLE_HEIGHT/2.0 + PADDLE_OFFSET).extend(0.0),
            scale: Vec2::new(PADDLE_WIDTH, PADDLE_HEIGHT).extend(1.0),
            ..default()
        },
        Player1Paddle,
        Collider,
    ));

    // AI paddle without Score component
    commands.spawn((
        Sprite::from_color(Color::srgb(0.0, 1.0, 0.0), Vec2::ONE),
        Transform {
            translation: Vec2::new(0.0, ARENA_HEIGHT - PADDLE_HEIGHT/2.0 - PADDLE_OFFSET).extend(0.0),
            scale: Vec2::new(PADDLE_WIDTH, PADDLE_HEIGHT).extend(1.0),
            ..default()
        },
        Player2Paddle,
        Collider,
    ));

    // Ball with Ball component
    commands.spawn((
        Mesh2d(meshes.add(Circle::new(10.0))),
        MeshMaterial2d(materials.add(Color::srgb(1.0, 1.0, 1.0))),
        Transform::from_xyz(0.0, 0.0, 0.0),
        Velocity(BALL_DIRECTION * BALL_SPEED),
        Ball,
    ));

    // Top wall
    commands.spawn((
        Wall,
        Sprite::from_color(Color::srgb(1.0, 1.0, 1.0), Vec2::ONE),
        Transform {
            translation: Vec2::new(0.0, ARENA_HEIGHT).extend(0.0),
            scale: Vec2::new(ARENA_WIDTH*2.0, WALL_THICKNESS).extend(1.0),
            ..default()
        }
    ));

    // Bottom wall
    commands.spawn((
        Wall,
        Sprite::from_color(Color::srgb(1.0, 1.0, 1.0), Vec2::ONE),
        Transform {
            translation: Vec2::new(0.0, -ARENA_HEIGHT).extend(0.0),
            scale: Vec2::new(ARENA_WIDTH*2.0, WALL_THICKNESS).extend(1.0),
            ..default()
        }
    ));

    // Left wall
    commands.spawn((
        Wall,
        Sprite::from_color(Color::srgb(1.0, 1.0, 1.0), Vec2::ONE),
        Transform {
            translation: Vec2::new(-ARENA_WIDTH, 0.0).extend(0.0),
            scale: Vec2::new(WALL_THICKNESS, ARENA_HEIGHT*2.0).extend(1.0),
            ..default()
        }
    ));

    // Right wall
    commands.spawn((
        Wall,
        Sprite::from_color(Color::srgb(1.0, 1.0, 1.0), Vec2::ONE),
        Transform {
            translation: Vec2::new(ARENA_WIDTH, 0.0).extend(0.0),
            scale: Vec2::new(WALL_THICKNESS, ARENA_HEIGHT*2.0).extend(1.0),
            ..default()
        }
    ));

}

fn user_paddle_system(
    window: Query<&Window>,
    mut paddle: Query<&mut Transform, With<Player1Paddle>>,
    input: Res<ButtonInput<KeyCode>>,
    time: Res<Time<Fixed>>,
) {
    let Ok(window) = window.single() else {
        return;
    };

    let Ok(mut transform) = paddle.single_mut() else {
        return;
    };
    let fspeed = PADDLE_SPEED * time.delta_secs();

    let mut x_change = transform.translation.x;
    if input.pressed(KeyCode::ArrowLeft) {
        x_change -= fspeed;
    }
    
    if input.pressed(KeyCode::ArrowRight) {
        x_change += fspeed;
    }

    transform.translation.x = (x_change).clamp(-ARENA_WIDTH + PADDLE_WIDTH/2.0, ARENA_WIDTH - PADDLE_WIDTH/2.0);

}

fn ai_paddle_system(
    paddle: Single<&mut Transform, With<Player2Paddle>>,
    ball: Single<&Transform, (With<Ball>, Without<Player2Paddle>)>,
    time: Res<Time<Fixed>>,
) {
    let ball_transform = ball.into_inner();

    let mut paddle_transform = paddle.into_inner();


    let fspeed = PADDLE_SPEED * time.delta_secs();
    let ball_x = ball_transform.translation.x;
    let paddle_x = paddle_transform.translation.x;

    let mut x_change = paddle_transform.translation.x;
    if ball_x > paddle_x {
        x_change += fspeed.min(ball_x - paddle_x);
    } 
    if ball_x < paddle_x {
        x_change -= fspeed.min(paddle_x - ball_x);
    }

    paddle_transform.translation.x = (x_change).clamp(-ARENA_WIDTH + PADDLE_WIDTH/2.0, ARENA_WIDTH - PADDLE_WIDTH/2.0);

}

fn velocity_system(
    mut moving_objects: Query<(&Velocity, &mut Transform)>,
    time: Res<Time<Fixed>>,
) {
    for (velocity, mut transform) in moving_objects.iter_mut() {
        let new_pos = transform.translation.truncate() + velocity.0 * time.delta_secs();
        transform.translation.x = new_pos.x;
        transform.translation.y = new_pos.y;
    }
}


fn collision_system(
    ball_query: Single<(&mut Velocity, &Transform), With<Ball>>,
    collider_query: Query<&Transform, With<Collider>>
) {

    let (mut ball_velocity, ball_transform) = ball_query.into_inner();

    for collider_transform in &collider_query {
        let collision = ball_collision(
            BoundingCircle::new(ball_transform.translation.truncate(), BALL_RADIUS),
            Aabb2d::new(
                collider_transform.translation.truncate(),
                collider_transform.scale.truncate() / 2.,
            ),
        );

        if let Some(collision) = collision {
            // Reflect the ball's velocity when it collides
            let mut reflect_x = false;
            let mut reflect_y = false;

            // Reflect only if the velocity is in the opposite direction of the collision
            // This prevents the ball from getting stuck inside the bar
            match collision {
                Collision::Left => reflect_x = ball_velocity.x > 0.0,
                Collision::Right => reflect_x = ball_velocity.x < 0.0,
                Collision::Top => reflect_y = ball_velocity.y < 0.0,
                Collision::Bottom => reflect_y = ball_velocity.y > 0.0,
            }

            // Reflect velocity on the x-axis if we hit something on the x-axis
            if reflect_x {
                ball_velocity.x = -ball_velocity.x;
            }

            // Reflect velocity on the y-axis if we hit something on the y-axis
            if reflect_y {
                ball_velocity.y = -ball_velocity.y;
            }
        }
    }

}


#[derive(Debug, PartialEq, Eq, Copy, Clone)]
enum Collision {
    Left,
    Right,
    Top,
    Bottom,
}

// Returns `Some` if `ball` collides with `bounding_box`.
// The returned `Collision` is the side of `bounding_box` that `ball` hit.
fn ball_collision(ball: BoundingCircle, bounding_box: Aabb2d) -> Option<Collision> {
    if !ball.intersects(&bounding_box) {
        return None;
    }

    let closest = bounding_box.closest_point(ball.center());
    let offset = ball.center() - closest;
    let side = if offset.x.abs() > offset.y.abs() {
        if offset.x < 0. {
            Collision::Left
        } else {
            Collision::Right
        }
    } else if offset.y > 0. {
        Collision::Top
    } else {
        Collision::Bottom
    };

    Some(side)
}