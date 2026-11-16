use bevy::input::common_conditions::input_just_pressed;

use crate::prelude::*;

pub struct PlayerPlugin;
impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, Player::spawn.spawn())
            .add_systems(
                Update,
                (
                    Player::respawn_player.run_if(input_just_pressed(KeyCode::KeyR)),
                    Player::move_player,
                    Player::apply_gravity,
                    Player::apply_velocity,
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
const GRAVITY: f32 = -20.;
const TERMINAL_VELOCITY: f32 = -20.;

component!(
    /// The current player.
    #[require(RigidBody::Kinematic, PlayerVelocity)]
    pub struct Player;
);
component!(
    /// The preferred velocity
    #[derive(Default, PartialEq, Clone, Copy)]
    pub struct PlayerVelocity(LinearVelocity);
);
component!(
    /// Present if the player is grounded
    pub struct IsGrounded;
);

// A lot of this code is taken from
// https://github.com/avianphysics/avian/blob/2c2d6934e3a1dac8cbac8efd3d0c42d66b9ac56e/crates/avian2d/examples/kinematic_character_2d/plugin.rs
impl Player {
    pub fn spawn() -> impl Scene {
        bsn! {
            #Player
            Player
            Collider::rectangle(1., 1.5)
            Transform::from_xyz(0., 5., 1.)
        }
    }

    pub fn respawn_player(mut players: Query<(&mut LinearVelocity, &mut Transform), With<Player>>) {
        for (mut velocity, mut transform) in &mut players {
            velocity.0 = Vec2::ZERO;
            *transform = Transform::from_xyz(0., 5., 1.);
        }
    }

    pub fn move_player(
        time: Res<Time<Fixed>>,
        keyboard: Res<ButtonInput<KeyCode>>,
        mut players: Query<&mut PlayerVelocity, With<Player>>,
    ) {
        let left = keyboard.any_pressed([KeyCode::KeyH]);
        let right = keyboard.any_pressed([KeyCode::KeyE]);
        let horizontal = right as i8 - left as i8;

        for mut velocity in &mut players {
            let acceleration = if horizontal == 0 {
                DECELERATION
            } else {
                ACCELERATION
            };
            let max_speed = if horizontal == 0 {
                0.
            } else {
                MAX_SPEED * horizontal as f32
            };

            velocity.x = velocity
                .x
                .approach(max_speed, acceleration * time.delta_secs());
        }
    }

    pub fn apply_gravity(
        time: Res<Time<Fixed>>,
        mut players: Query<&mut PlayerVelocity, With<Player>>,
    ) {
        let delta_secs = time.delta_secs();

        for mut velocity in &mut players {
            velocity.y = velocity
                .y
                // negative approach pushes away. we want to go towards gravity.
                .approach(TERMINAL_VELOCITY, -GRAVITY * delta_secs);
        }
    }

    pub fn apply_velocity(mut players: Query<(&PlayerVelocity, &mut LinearVelocity)>) {
        for (velocity, mut physics_velocity) in &mut players {
            *physics_velocity = velocity.0;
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
        time: Res<Time>,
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

            // If we hit the ground or a ceiling, update the velocity along the up-direction
            // to prevent accumulating velocity along the ground normal when hitting slopes,
            // and to prevent sticking to ceilings when jumping.
            if hit_ground_or_ceiling {
                let up = transform.up().xy();
                let velocity_along_up = lin_vel.dot(up);
                let new_velocity_along_up = projected_velocity.dot(up);
                lin_vel.0 += (new_velocity_along_up - velocity_along_up) * up;
            }
        }
    }
}
