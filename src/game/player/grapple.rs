use crate::{game::entity::grapple_spot::GrappleSpot, prelude::*};

const MIN_GRAPPLE_DISTANCE: f32 = 2. * TILE_SIZE_F;
const MAX_GRAPPLE_DISTANCE: f32 = 10. * TILE_SIZE_F;
/// If the player is this much below the grapple spot (or higher), it will
/// deny the spot.
const MAX_Y_DIFFERENCE: f32 = TILE_SIZE_F / 2.;

pub struct GrapplePlugin;
impl Plugin for GrapplePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, Grappling::grapple);
    }
}

#[derive(Component, Reflect)]
pub struct Grappling {
    entity: Entity,
}
impl Grappling {
    pub fn grapple_center(pos: GlobalPosition, collider: &Collider) -> GlobalPosition {
        let global_collider = collider.offset_position(pos);
        let bottom_left = vec2(global_collider.left(), global_collider.bottom());
        let top_right = vec2(global_collider.right(), global_collider.top());
        GlobalPosition::new(bottom_left.midpoint(top_right))
    }

    pub fn get_grapple_spot(
        player_pos: GlobalPosition,
        grapple_spots: impl Iterator<Item = (Entity, &GlobalPosition, &Collider)>,
        mut collisions: impl Iterator<Item = (&GlobalPosition, &Collider)>,
    ) -> Option<Entity> {
        // find all grapple spots close enough
        let mut grapple_spots = grapple_spots
            .map(|(e, pos, col)| (e, Self::grapple_center(*pos, col)))
            .filter_map(|(e, grapple_pos)| {
                let distance = player_pos.as_raw().distance_squared(grapple_pos.as_raw());

                if distance > MAX_GRAPPLE_DISTANCE.squared()
                    || distance < MIN_GRAPPLE_DISTANCE.squared()
                    || (grapple_pos - player_pos).as_raw().y < MAX_Y_DIFFERENCE
                {
                    None
                } else {
                    Some((e, grapple_pos, distance))
                }
            })
            .collect::<Vec<_>>();
        grapple_spots.sort_by_cached_key(|(_, _, distance)| *distance as i32);
        // find the shortest where the line from the player to the hookspot
        // is clear from solid collision
        grapple_spots
            .into_iter()
            .find(|(_, e, _)| {
                let line = Line::new(player_pos.into_position(), e.into_position());
                !collisions.any(|(position, collision)| {
                    line.intersects_any(&collision.offset_position(*position))
                })
            })
            .map(|(e, _, _)| e)
    }

    pub fn grapple(
        players: Query<(Entity, &GlobalPosition), (With<Player>, Without<Grappling>)>,
        grapple_spots: Query<(Entity, &GlobalPosition, &Collider), With<GrappleSpot>>,
        collisions: Query<(&GlobalPosition, &Collider), With<SolidCollision>>,
        mut gizmos: Gizmos,
    ) {
        for (entity, player_pos) in players {
            let Some(grapple_spot) =
                Self::get_grapple_spot(*player_pos, grapple_spots.iter(), collisions.iter())
            else {
                continue;
            };
            let (_, grapple_pos, grapple_collider) = grapple_spots.get(grapple_spot).unwrap();
            let center = Self::grapple_center(*grapple_pos, grapple_collider);

            gizmos.line_2d(player_pos.as_raw(), center.as_raw(), Color::WHITE);
        }
    }
}
