use bevy::{
    color::Color,
    math::bounding::{Aabb2d, BoundingCircle, BoundingVolume, IntersectsVolume},
    prelude::*,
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
        .insert_resource(P1Score(0))
        .insert_resource(P2Score(0))
        .add_systems(Startup, setup)
        .add_systems(
            FixedUpdate,
            (
                velocity_system,
                user_paddle_system,
                ai_paddle_system,
                collision_system,
            )
                .chain(),
        )
        .add_systems(Update, update_scoreboard)
        .run();

    println!("Hello, world!");
}

#[derive(Component, Default)]
struct Collider;

#[derive(Component, Default)]
struct Paddle;

#[derive(Component)]
#[require(Paddle)]
struct Player1Paddle;

#[derive(Component)]
#[require(Paddle)]
struct Player2Paddle;

#[derive(Component)]
struct Ball;

#[derive(Component, Deref, DerefMut)]
struct Velocity(Vec2);

#[derive(Component)]
#[require(Collider)]
struct Wall;

#[derive(Resource, Deref, DerefMut)]
struct P1Score(usize);

#[derive(Resource, Deref, DerefMut)]
struct P2Score(usize);

#[derive(Component)]
struct ScoreboardUi;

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
            translation: Vec2::new(0.0, -ARENA_HEIGHT + PADDLE_HEIGHT / 2.0 + PADDLE_OFFSET)
                .extend(0.0),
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
            translation: Vec2::new(0.0, ARENA_HEIGHT - PADDLE_HEIGHT / 2.0 - PADDLE_OFFSET)
                .extend(0.0),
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
            scale: Vec2::new(ARENA_WIDTH * 2.0, WALL_THICKNESS).extend(1.0),
            ..default()
        },
    ));

    // Bottom wall
    commands.spawn((
        Wall,
        Sprite::from_color(Color::srgb(1.0, 1.0, 1.0), Vec2::ONE),
        Transform {
            translation: Vec2::new(0.0, -ARENA_HEIGHT).extend(0.0),
            scale: Vec2::new(ARENA_WIDTH * 2.0, WALL_THICKNESS).extend(1.0),
            ..default()
        },
    ));

    // Left wall
    commands.spawn((
        Wall,
        Sprite::from_color(Color::srgb(1.0, 1.0, 1.0), Vec2::ONE),
        Transform {
            translation: Vec2::new(-ARENA_WIDTH, 0.0).extend(0.0),
            scale: Vec2::new(WALL_THICKNESS, ARENA_HEIGHT * 2.0).extend(1.0),
            ..default()
        },
    ));

    // Right wall
    commands.spawn((
        Wall,
        Sprite::from_color(Color::srgb(1.0, 1.0, 1.0), Vec2::ONE),
        Transform {
            translation: Vec2::new(ARENA_WIDTH, 0.0).extend(0.0),
            scale: Vec2::new(WALL_THICKNESS, ARENA_HEIGHT * 2.0).extend(1.0),
            ..default()
        },
    ));

    // Scoreboard
    commands.spawn((
        Text::new("Score: "),
        TextFont {
            font_size: 20.0,
            ..default()
        },
        TextColor(Color::srgb(1.0, 1.0, 1.0)),
        ScoreboardUi,
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(10.0),
            left: Val::Px(10.0),
            ..default()
        },
        children![(
            TextSpan::default(),
            TextFont {
                font_size: 20.0,
                ..default()
            },
            TextColor(Color::srgb(1.0, 1.0, 1.0)),
        )],
    ));
}

fn user_paddle_system(
    window: Query<&Window>,
    mut paddle: Query<&mut Transform, With<Player1Paddle>>,
    input: Res<ButtonInput<KeyCode>>,
    time: Res<Time<Fixed>>,
) {
    let Ok(_) = window.single() else {
        // Would use to make dynamic board size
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

    transform.translation.x = (x_change).clamp(
        -ARENA_WIDTH + PADDLE_WIDTH / 2.0,
        ARENA_WIDTH - PADDLE_WIDTH / 2.0,
    );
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

    paddle_transform.translation.x = (x_change).clamp(
        -ARENA_WIDTH + PADDLE_WIDTH / 2.0,
        ARENA_WIDTH - PADDLE_WIDTH / 2.0,
    );
}

fn velocity_system(mut moving_objects: Query<(&Velocity, &mut Transform)>, time: Res<Time<Fixed>>) {
    for (velocity, mut transform) in moving_objects.iter_mut() {
        let new_pos = transform.translation.truncate() + velocity.0 * time.delta_secs();
        transform.translation.x = new_pos.x;
        transform.translation.y = new_pos.y;
    }
}

// Returns the angle of the ball's velocity after bouncing off the paddle
fn bounce_angle(ball_point: Vec2, paddle_point: Vec2, paddle_width: f32) -> f32 {
    let relative_x = ball_point.x - paddle_point.x + paddle_width / 2.0;
    let lerped = (relative_x / paddle_width).clamp(0.0, 1.0);
    let start = -100.0;
    let end = 100.0;
    let angle = start.lerp(end, lerped);
    angle
}

fn collision_system(
    ball_query: Single<(&mut Velocity, &Transform), With<Ball>>,
    collider_query: Query<
        (
            &Transform,
            Option<&Paddle>,
            Option<&Player1Paddle>,
            Option<&Player2Paddle>,
            Option<&Wall>,
        ),
        With<Collider>,
    >,
    mut score: ResMut<P1Score>,
    mut score2: ResMut<P2Score>,
) {
    let (mut ball_velocity, ball_transform) = ball_query.into_inner();

    for (collider_transform, paddle, player1, player2, wall) in &collider_query {
        let collision = ball_collision(
            BoundingCircle::new(ball_transform.translation.truncate(), BALL_RADIUS),
            Aabb2d::new(
                collider_transform.translation.truncate(),
                collider_transform.scale.truncate() / 2.,
            ),
        );

        if let Some(collision) = collision {
            match (collision, player1, player2, wall) {
                (Collision::Top, Some(_), None, None) => {
                    **score = (*score).saturating_add(1);
                }
                (Collision::Bottom, None, Some(_), None) => {
                    **score2 = (*score2).saturating_add(1);
                }
                (Collision::Top, None, None, Some(_)) => {
                    **score = (*score).saturating_sub(1);
                }
                (Collision::Bottom, None, None, Some(_)) => {
                    **score2 = (*score2).saturating_sub(1);
                }
                _ => {}
            }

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

            if let Some(_) = paddle {
                // Collision with paddle reflections depends on point of contact

                if reflect_y {
                    ball_velocity.y = -ball_velocity.y;
                }

                let angle = bounce_angle(
                    ball_transform.translation.truncate(),
                    collider_transform.translation.truncate(),
                    collider_transform.scale.x,
                );

                let new_angle = (ball_velocity.x + angle).clamp(-400.0, 400.0);

                ball_velocity.x = new_angle;

                println!("ball_velocity.x: {}", ball_velocity.x);
            } else {
                // Standard collision with wall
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
}

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
enum Collision {
    Left,
    Right,
    Top,
    Bottom,
}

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

fn update_scoreboard(
    score: Res<P1Score>,
    score2: Res<P2Score>,
    score_root: Single<Entity, (With<ScoreboardUi>, With<Text>)>,
    mut writer: TextUiWriter,
) {
    let score_test = format!("Player 1: {} Player 2: {}", **score, **score2);
    *writer.text(*score_root, 1) = score_test;
}
