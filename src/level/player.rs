use std::time::Duration;

use bevy::input::common_conditions::input_just_pressed;

use crate::prelude::*;

pub struct PlayerPlugin;
impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, Player::spawn)
            .add_systems(
                Update,
                (
                    Player::respawn_player.run_if(input_just_pressed(KeyCode::KeyR)),
                    PlayerInput::update_input,
                    Player::update_visuals,
                )
                    .chain(),
            )
            .add_systems(
                FixedUpdate,
                (
                    PlayerInput::tick,
                    Player::update_grounded,
                    PlayerInput::update_coyote,
                    Player::move_player,
                    Player::apply_gravity,
                    Player::move_and_slide,
                )
                    .chain(),
            )
            .insert_resource(Gravity(Vec2::NEG_Y * 1000.0));
    }
}

const ACCELERATION: f32 = 60.;
const MAX_SPEED: f32 = 10.;
const DECELERATION: f32 = 50.;
const AIR_ACCELERATION_FACTOR: f32 = 0.7;
const JUMP_VELOCITY: f32 = 20.;
const BUFFERED_JUMP_DURATION: Duration = Duration::from_millis(150);
const COYOTE_DURATION: Duration = Duration::from_millis(150);
const GRAVITY: f32 = -50.;
const TERMINAL_VELOCITY: f32 = -20.;

component!(
    /// The current player.
    #[require(RigidBody::Kinematic, PlayerInput)]
    pub struct Player;
);
component!(
    /// Present if the player is grounded
    pub struct Grounded;
);

#[derive(Component, Reflect, Clone)]
pub struct PlayerInput {
    /// If not finished, a jump is ready to be consumed.
    buffered_jump_timer: Timer,
    /// How long after leaving a platform the player is allowed to jump for.
    coyote_timer: Timer,
    /// From -1.0 (left) to 1.0 (right)
    horizontal_direction: f32,
}
impl Default for PlayerInput {
    fn default() -> Self {
        let mut buffered_jump_timer = Timer::new(BUFFERED_JUMP_DURATION, TimerMode::Once);
        buffered_jump_timer.finish();

        let mut coyote_timer = Timer::new(COYOTE_DURATION, TimerMode::Once);
        coyote_timer.finish();

        Self {
            buffered_jump_timer,
            coyote_timer,
            horizontal_direction: 0.,
        }
    }
}
impl PlayerInput {
    pub fn tick(mut query: Query<&mut PlayerInput>, time: Res<Time<Fixed>>) {
        for mut q in &mut query {
            q.buffered_jump_timer.tick(time.delta());
            q.coyote_timer.tick(time.delta());
        }
    }

    pub fn update_input(mut query: Query<&mut PlayerInput>, keyboard: Res<ButtonInput<KeyCode>>) {
        const JUMP_KEYS: [KeyCode; 1] = [KeyCode::KeyS];
        const LEFT_KEYS: [KeyCode; 1] = [KeyCode::KeyH];
        const RIGHT_KEYS: [KeyCode; 1] = [KeyCode::KeyE];

        for mut q in &mut query {
            if keyboard.any_just_pressed(JUMP_KEYS) {
                q.buffered_jump_timer.reset();
            } else if !keyboard.any_pressed(JUMP_KEYS) {
                q.buffered_jump_timer.finish();
            }

            let left = keyboard.any_pressed(LEFT_KEYS);
            let right = keyboard.any_pressed(RIGHT_KEYS);
            q.horizontal_direction = (right as i8 - left as i8) as f32;
        }
    }

    pub fn update_coyote(mut query: Query<&mut PlayerInput, With<Grounded>>) {
        for mut q in &mut query {
            q.coyote_timer.reset();
        }
    }
}

// A lot of this code is taken from
// https://github.com/avianphysics/avian/blob/2c2d6934e3a1dac8cbac8efd3d0c42d66b9ac56e/crates/avian2d/examples/kinematic_character_2d/plugin.rs
impl Player {
    pub fn spawn(
        mut commands: Commands,
        mut meshes: ResMut<Assets<Mesh>>,
        mut materials: ResMut<Assets<ColorMaterial>>,
    ) {
        let scene = bsn! {
            #Player
            Player
            Collider::rectangle(0.95, 1.5)
            Transform::from_xyz(0., 5., 1.)
            Mesh2d({ meshes.add(Rectangle::new(1., 1.)) })
            MeshMaterial2d::<ColorMaterial>({ materials.add(Color::srgb(1., 0., 0.)) })
        };
        commands.spawn_scene(scene);
    }

    pub fn update_visuals(
        mut meshes: ResMut<Assets<Mesh>>,
        players: Query<(&Collider, &Mesh2d), With<Player>>,
    ) {
        for (collider, mesh) in players {
            let size = collider.aabb(Vec2::ZERO, Rot2::IDENTITY, 0.).size();
            *meshes.get_mut(mesh).unwrap() = Rectangle::from_size(size).into();
        }
    }

    pub fn respawn_player(mut players: Query<(&mut LinearVelocity, &mut Transform), With<Player>>) {
        for (mut velocity, mut transform) in &mut players {
            velocity.0 = Vec2::ZERO;
            *transform = Transform::from_xyz(0., 5., 1.);
        }
    }

    /// Updates the [`Grounded`] status
    fn update_grounded(
        mut commands: Commands,
        mut query: Query<(Entity, &Collider, &GlobalTransform), With<Player>>,
        spatial_query: SpatialQuery,
    ) {
        for (entity, collider, global_transform) in &mut query {
            let rotation = Rotation::from(global_transform.rotation());

            // Cast the shape downward to check for ground
            let hit = spatial_query.cast_shape(
                collider,
                global_transform.translation().xy(),
                rotation,
                Dir2::new_unchecked(global_transform.down().xy()),
                &ShapeCastConfig::from_max_distance(0.1),
                &SpatialQueryFilter::from_excluded_entities([entity]),
            );

            // The character is grounded if we hit a surface that isn't too steep
            let is_grounded = hit.is_some_and(|hit| {
                let up = global_transform.up().xy();
                (rotation * hit.normal1).angle_to(up).abs() == 0.
            });

            // Update grounded state
            if is_grounded {
                commands.entity(entity).insert(Grounded);
            } else {
                commands.entity(entity).remove::<Grounded>();
            }
        }
    }

    pub fn move_player(
        time: Res<Time<Fixed>>,
        mut players: Query<
            (&mut LinearVelocity, &mut PlayerInput, Option<&Grounded>),
            With<Player>,
        >,
    ) {
        for (mut velocity, mut input, grounded) in &mut players {
            let is_grounded = grounded.is_some();

            let acceleration = if input.horizontal_direction == 0. {
                DECELERATION
            } else {
                ACCELERATION
            };
            let acceleration = if is_grounded {
                acceleration
            } else {
                acceleration * AIR_ACCELERATION_FACTOR
            };

            let max_speed = if input.horizontal_direction == 0. {
                0.
            } else {
                MAX_SPEED * input.horizontal_direction
            };

            velocity.x = velocity
                .x
                .approach(max_speed, acceleration * time.delta_secs());

            if !input.buffered_jump_timer.is_finished() && !input.coyote_timer.is_finished() {
                input.buffered_jump_timer.finish();
                input.coyote_timer.finish();
                velocity.y = JUMP_VELOCITY;
            }
        }
    }

    pub fn apply_gravity(
        time: Res<Time<Fixed>>,
        mut players: Query<&mut LinearVelocity, (With<Player>, Without<Grounded>)>,
    ) {
        let delta_secs = time.delta_secs();

        for mut velocity in &mut players {
            velocity.y = velocity
                .y
                // negative approach pushes away. we want to go towards gravity.
                .approach(TERMINAL_VELOCITY, -GRAVITY * delta_secs);
        }
    }

    /// Because this is a kinematic controller, collisions aren't done for us
    /// and we need to do it ourselves. That is what this is.
    ///
    /// Performs move-and-slide for character controllers, moving them
    /// according to their velocity and sliding along any contact surfaces.
    fn move_and_slide(
        mut query: Query<(Entity, &mut Transform, &mut LinearVelocity, &Collider), With<Player>>,
        move_and_slide: MoveAndSlide,
        time: Res<Time<Fixed>>,
    ) {
        for (entity, mut transform, mut lin_vel, collider) in &mut query {
            let mut hit_ground_or_ceiling = false;

            let up = transform.up().xy();

            // Perform move-and-slide
            let MoveAndSlideOutput {
                position: new_position,
                projected_velocity,
            } = move_and_slide.move_and_slide(
                collider,
                transform.translation.xy(),
                Rotation::from(transform.rotation),
                lin_vel.0,
                time.delta(),
                &MoveAndSlideConfig::default(),
                &SpatialQueryFilter::from_excluded_entities([entity]),
                |hit| {
                    // This callback is called for each surface we collide
                    // with during move-and-slide.
                    // Determine if the surface is ground based on the angle between the up-vector and the hit normal.
                    let angle = up.angle_to(**hit.normal).abs();
                    let is_ground = angle == 0.;
                    let is_ceiling = angle >= PI;

                    if is_ground || is_ceiling {
                        // We hit a ground or ceiling surface!
                        hit_ground_or_ceiling = true;
                        hit.velocity.y = 0.;
                    }

                    // Accept the hit and continue the move-and-slide algorithm with the modified velocity.
                    MoveAndSlideHitResponse::Accept
                },
            );

            // Update position to the final position calculated by move-and-slide.
            transform.translation = new_position.extend(transform.translation.z);
            lin_vel.0 = projected_velocity;
        }
    }
}
