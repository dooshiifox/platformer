use crate::prelude::*;

pub struct DebugCollidersPlugin;
impl Plugin for DebugCollidersPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            render_gizmos.run_if(super::DebugFlag::is_enabled),
        );
    }
}

fn render_gizmos(
    mut gizmos: Gizmos,
    colliders: Query<(
        &Collider,
        &GlobalPosition,
        Option<&SolidCollision>,
        Option<&KillCollision>,
        Option<&DetectionCollision>,
        Option<&Player>,
    )>,
) {
    for (collider, position, solid, kill, detector, player) in colliders {
        let color = if player.is_some() {
            Color::srgb(1., 1., 0.)
        } else if kill.is_some() {
            Color::srgb(1., 0., 0.)
        } else if solid.is_some() {
            Color::srgb(0., 0., 1.)
        } else if detector.is_some() {
            Color::srgb(1., 0., 1.)
        } else {
            Color::srgb(0., 0., 0.)
        };

        collider
            .offset_position(*position)
            .render(&mut gizmos, color);
    }
}
