use std::f32::consts::PI;

use crate::{
    game::{
        entity::grapple_spot::GrappleSpot,
        player::{GRAVITY, Grounded, PlayerInput},
    },
    prelude::*,
};

const MIN_GRAPPLE_DISTANCE: f32 = 2. * TILE_SIZE_F;
const MAX_GRAPPLE_DISTANCE: f32 = 10. * TILE_SIZE_F;
const MIN_GRAPPLE_HOLD_DISTANCE: f32 = 1. * TILE_SIZE_F;
const MAX_GRAPPLE_HOLD_DISTANCE: f32 = 14. * TILE_SIZE_F;
/// If the player is this much below the grapple spot (or higher), it will
/// deny the spot.
const MAX_Y_DIFFERENCE: f32 = TILE_SIZE_F / 2.;
const MAX_Y_HOLD_DIFFERENCE: f32 = 0.;
/// The speed multiplier applied when the user starts swinging
/// and also when they stops swinging
const SPEED_MULT: f32 = 1.2;
/// The amount that holding a directional input affects the swing.
const INPUT_FORCE: f32 = 200.;

pub struct GrapplePlugin;
impl Plugin for GrapplePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            (
                Grappling::grapple,
                Grappling::cancel_grapple,
                Grappling::grapple_momentum.after(Player::apply_gravity),
                Grappling::grapple_sound,
            )
                .chain()
                .after(Player::update_grounded)
                .before(Player::collide),
        );
    }
}

#[derive(Component, Reflect)]
pub struct Grappling {
    entity: Entity,
    sound_entity: Option<Entity>,
}
impl Grappling {
    pub fn grapple_center(pos: GlobalPosition, collider: &Collider) -> GlobalPosition {
        let global_collider = collider.offset_position(pos);
        let bottom_left = vec2(global_collider.left(), global_collider.bottom());
        let top_right = vec2(global_collider.right(), global_collider.top());
        GlobalPosition::new(bottom_left.midpoint(top_right))
    }

    pub fn get_grapple_spot<'a, F, I>(
        player_pos: GlobalPosition,
        grapple_spots: impl Iterator<Item = (Entity, &GlobalPosition, &Collider)>,
        mut collisions: F,
    ) -> Option<Entity>
    where
        F: FnMut() -> I,
        I: Iterator<Item = (&'a GlobalPosition, &'a Collider)>,
    {
        // find all grapple spots close enough
        let mut grapple_spots = grapple_spots
            .map(|(e, pos, col)| (e, Self::grapple_center(*pos, col)))
            .filter_map(|(e, grapple_pos)| {
                let distance_sq = player_pos.as_raw().distance_squared(grapple_pos.as_raw());

                if Self::is_valid_distance(player_pos, grapple_pos, false) {
                    Some((e, grapple_pos, distance_sq))
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        grapple_spots.sort_by_key(|(_, _, distance_sq)| *distance_sq as u64);
        // find the shortest where the line from the player to the hookspot
        // is clear from solid collision
        grapple_spots
            .into_iter()
            .find(|(_, grapple_pos, _)| Self::has_los(player_pos, *grapple_pos, collisions()))
            .map(|(e, _, _)| e)
    }

    pub fn is_valid_grapple_spot(
        player_pos: GlobalPosition,
        grapple_pos: GlobalPosition,
        grapple_collider: &Collider,
        collisions: impl Iterator<Item = (&GlobalPosition, &Collider)>,
        holding: bool,
    ) -> bool {
        let grapple_pos = Self::grapple_center(grapple_pos, grapple_collider);
        Self::is_valid_distance(player_pos, grapple_pos, holding)
            && Self::has_los(player_pos, grapple_pos, collisions)
    }

    pub fn is_valid_distance(
        player_pos: GlobalPosition,
        grapple_pos: GlobalPosition,
        holding: bool,
    ) -> bool {
        let distance = player_pos.as_raw().distance_squared(grapple_pos.as_raw());
        let min = if holding {
            MIN_GRAPPLE_HOLD_DISTANCE
        } else {
            MIN_GRAPPLE_DISTANCE
        };
        let max = if holding {
            MAX_GRAPPLE_HOLD_DISTANCE
        } else {
            MAX_GRAPPLE_DISTANCE
        };
        let y_diff = if holding {
            MAX_Y_HOLD_DIFFERENCE
        } else {
            MAX_Y_DIFFERENCE
        };

        distance >= min.squared()
            && distance <= max.squared()
            && (grapple_pos - player_pos).as_raw().y >= y_diff
    }

    pub fn has_los(
        player_pos: GlobalPosition,
        grapple_pos: GlobalPosition,
        mut collisions: impl Iterator<Item = (&GlobalPosition, &Collider)>,
    ) -> bool {
        let line = Line::new(player_pos.into_position(), grapple_pos.into_position());
        !collisions
            .any(|(position, collision)| line.intersects_any(&collision.offset_position(*position)))
    }

    pub fn grapple(
        mut commands: Commands,
        players: Query<
            (
                Entity,
                &GlobalPosition,
                &mut PlayerInput,
                &mut LinearVelocity,
                Has<Grounded>,
            ),
            (With<Player>, Without<Grappling>),
        >,
        grapple_spots: Query<(Entity, &GlobalPosition, &Collider, &GrappleSpot)>,
        collisions: Query<(&GlobalPosition, &Collider), With<SolidCollision>>,
        mut audio: AudioRes,
        mut gizmos: Gizmos,
    ) {
        for (entity, player_pos, mut input, mut velocity, is_grounded) in players {
            if is_grounded || !input.coyote_timer.is_finished() {
                continue;
            }

            let Some(grapple_spot_entity) = Self::get_grapple_spot(
                *player_pos,
                grapple_spots
                    .iter()
                    .map(|(entity, pos, collider, _)| (entity, pos, collider)),
                || collisions.iter(),
            ) else {
                continue;
            };
            let (_, grapple_pos, grapple_collider, grapple_info) =
                grapple_spots.get(grapple_spot_entity).unwrap();
            let center = Self::grapple_center(*grapple_pos, grapple_collider);

            gizmos.line_2d(
                player_pos.as_raw(),
                center.as_raw(),
                Color::srgba(1., 1., 1., 0.2),
            );

            // theres a jump to be consumed, use it on the grapple
            if !input.buffered_jump_timer.is_finished() {
                let sound_entity = grapple_info
                    .sfx_swing
                    .as_ref()
                    .and_then(|sounds| audio.play_sfx_on(sounds, entity));
                grapple_info
                    .sfx_hook
                    .as_ref()
                    .map(|sounds| audio.play_sfx_on(sounds, grapple_spot_entity));
                grapple_info
                    .sfx_throw
                    .as_ref()
                    .map(|sounds| audio.play_sfx_at(sounds, *player_pos));

                commands.entity(entity).insert(Grappling {
                    entity: grapple_spot_entity,
                    sound_entity,
                });
                input.buffered_jump_timer.finish();
                **velocity *= SPEED_MULT;
            }
        }
    }

    pub fn cancel_grapple(
        mut commands: Commands,
        input: Res<ButtonInput<KeyCode>>,
        players: Query<
            (
                Entity,
                &GlobalPosition,
                &mut LinearVelocity,
                &Grappling,
                Has<Grounded>,
            ),
            With<Player>,
        >,
        grapple_spots: Query<(Entity, &GlobalPosition, &Collider), With<GrappleSpot>>,
        collisions: Query<(&GlobalPosition, &Collider), With<SolidCollision>>,
    ) {
        for (player, pos, mut velocity, grappling, is_grounded) in players {
            let mut cancel_grapple = false;
            if !input.any_pressed([KeyCode::KeyS]) {
                // no longer holding the grapple button
                cancel_grapple = true;
            } else if is_grounded {
                // touching the ground
                cancel_grapple = true;
            } else if let Ok(grapple_spot) = grapple_spots.get(grappling.entity) {
                // line between grapple spot and player is interupted or the player is too far away.
                // in the future maybe we let the grapple line twist around terrain?
                // for now its a bit too hard
                if !Self::is_valid_grapple_spot(
                    *pos,
                    *grapple_spot.1,
                    grapple_spot.2,
                    collisions.iter(),
                    true,
                ) {
                    cancel_grapple = true;
                }
            } else {
                // grapple spot is gone
                cancel_grapple = true;
            }

            if cancel_grapple {
                commands.entity(player).remove::<Self>();
                if let Some(e) = grappling.sound_entity {
                    commands.entity(e).despawn();
                }
                **velocity *= SPEED_MULT;
            }
        }
    }

    pub fn grapple_momentum(
        mut players: Query<
            (
                Entity,
                &GlobalPosition,
                &PlayerInput,
                &mut LinearVelocity,
                &Grappling,
            ),
            With<Player>,
        >,
        grapple_spots: Query<(Entity, &GlobalPosition, &Collider), With<GrappleSpot>>,
        time: Res<Time<Fixed>>,
        mut gizmos: Gizmos,
    ) {
        for (_player, player_pos, input, mut velocity, grappling) in &mut players {
            let Ok((_grapple_entity, grapple_pos, grapple_collider)) =
                grapple_spots.get(grappling.entity)
            else {
                continue;
            };
            let grapple_pos = Self::grapple_center(*grapple_pos, grapple_collider);

            // take the current momentum, redirect it to the tangent of the grapple line
            let angle_to_grapple = (player_pos.as_raw() - grapple_pos.as_raw()).to_angle();
            let target_velocity = velocity.length() * velocity.x.signum();
            let angle_to_vertical = angle_to_grapple + PI / 2.;
            let gravity_force = (angle_to_vertical.sin() * GRAVITY) * time.delta_secs();
            let input_force = input.horizontal_direction * INPUT_FORCE * time.delta_secs();
            let angular_velocity = target_velocity + gravity_force + input_force;
            **velocity = Vec2::new(angular_velocity, 0.).rotate_angle(angle_to_vertical);

            let distance = player_pos.distance(grapple_pos);
            let gb = distance.remap(
                MAX_GRAPPLE_HOLD_DISTANCE * 0.6,
                MAX_GRAPPLE_HOLD_DISTANCE,
                1.,
                0.,
            );
            gizmos.line_2d(
                player_pos.as_raw(),
                grapple_pos.as_raw(),
                Color::srgba(1., gb, gb, 1.),
            );
            gizmos.text_2d(
                player_pos.as_raw() + Vec2::Y,
                &format!("{gb:.2}"),
                3.,
                Vec2::ZERO,
                Color::WHITE,
            );
        }
    }

    pub fn grapple_sound(
        players: Query<(&LinearVelocity, &Grappling, &GlobalPosition)>,
        grapple_spots: Query<(Entity, &GlobalPosition, &Collider), With<GrappleSpot>>,
        mut grappling_sounds: Query<(
            Entity,
            &mut SpatialAudioSink,
            &crate::audio::PreferredVolume,
        )>,
    ) {
        for (velocity, grappling, player_pos) in players {
            let Some(entity) = grappling.sound_entity else {
                continue;
            };
            let Ok((_, mut settings, preferred_vol)) = grappling_sounds.get_mut(entity) else {
                continue;
            };
            let Ok((_, grapple_pos, grapple_collider)) = grapple_spots.get(grappling.entity) else {
                continue;
            };

            let unclamped_volume = velocity.length() / (TILE_SIZE_F * 20.);
            let target_volume = unclamped_volume.clamp(0., 1.) * (**preferred_vol);
            settings.set_volume(bevy::audio::Volume::Linear(target_volume));

            let grapple_pos = Self::grapple_center(*grapple_pos, grapple_collider);
            let distance = player_pos.distance(grapple_pos);
            const MIN_SPEED: f32 = 1.0;
            const MAX_SPEED: f32 = 2.0;
            let speed = distance
                .remap(
                    MAX_GRAPPLE_HOLD_DISTANCE * 0.6,
                    MAX_GRAPPLE_HOLD_DISTANCE,
                    MIN_SPEED,
                    MAX_SPEED,
                )
                .clamp(MIN_SPEED, MAX_SPEED);
            settings.set_speed(speed);
        }
    }
}
