use std::any::TypeId;

use crate::{
    game::entity::{EditorEntity, GameEntity},
    prelude::*,
    state::ToolState,
};

pub mod message;
mod place;
mod ui;

pub struct EntitiesPlugin;
impl Plugin for EntitiesPlugin {
    fn build(&self, app: &mut App) {
        type DefaultEntity = crate::game::entity::spikes::Spikes;
        let default_editor_entity = DefaultEntity::editor_entries(app.world_mut())
            .into_iter()
            .next()
            .unwrap();
        app.insert_resource(DrawnEntity(
            TypeId::of::<DefaultEntity>(),
            default_editor_entity,
        ));

        app.add_plugins(message::PlaceEntityPlugin)
            .add_systems(OnEnterEditor, place::observe)
            .add_systems(
                OnEnter(ToolState::Entities),
                (ui::EntitiesUi::spawn, place::EditorGhostEntity::spawn),
            )
            .add_systems(
                Update,
                (
                    ui::EntitiesButton::update_selection,
                    place::EditorGhostEntity::update_position,
                    place::EditorGhostEntity::update_display,
                )
                    .run_in_state(ToolState::Entities),
            )
            .add_systems(
                OnExit(ToolState::Entities),
                (ui::EntitiesUi::despawn, place::EditorGhostEntity::despawn),
            );
    }
}

/// The entity to be placed
#[derive(Resource, Reflect, Debug, PartialEq, Clone)]
pub struct DrawnEntity(pub TypeId, pub EditorEntity);
