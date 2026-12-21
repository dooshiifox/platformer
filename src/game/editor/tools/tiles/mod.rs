pub mod brush;
pub mod place_tile;

use crate::{
    game::{editor::tools::cursor::EditorCursorPos, level::LevelParent},
    prelude::*,
    state::ToolState,
};

pub struct TilesPlugin;
impl Plugin for TilesPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(place_tile::PlaceTilePlugin)
            .add_systems(OnEnterEditor, observe)
            .add_systems(
                OnEnter(ToolState::Tiles),
                (EditorGhostBlock::spawn, TilesUi::spawn),
            )
            .add_systems(Update, EditorGhostBlock::update)
            .add_systems(OnExit(ToolState::Tiles), EditorGhostBlock::despawn)
            .add_observer(brush::stop_placing_blocks.run_in_editor());
    }
}

component!(
    /// The tiles UI
    pub struct TilesUi;
);
impl TilesUi {
    fn spawn(mut commands: Commands, root: Single<Entity, With<super::EditorUi>>) {
        commands
            .spawn((
                TilesUi,
                Node {
                    flex_grow: 1.,
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
                ChildOf(*root),
            ))
            .with_children(|spawner| {});
    }
}

resource!(
    /// The tile to be drawn
    pub struct DrawnTile(pub Identifier);
);

component!(
    /// A marker for the entity used to indicate where a block will be placed.
    pub struct EditorGhostBlock;
);
impl EditorGhostBlock {
    fn spawn(
        mut commands: Commands,
        cursor_pos: Res<EditorCursorPos>,
        level: Single<Entity, With<LevelParent>>,
        mut meshes: ResMut<Assets<Mesh>>,
        mut materials: ResMut<Assets<ColorMaterial>>,
    ) {
        let Some(cursor_pos) = **cursor_pos else {
            return;
        };
        let mesh = meshes.add(bevy::prelude::Rectangle::new(TILE_SIZE_F, TILE_SIZE_F));
        let material = materials.add(Color::srgba(1., 1., 1., 0.1));

        commands.spawn((
            cursor_pos.tile_aligned(),
            Depth::FgTileGhostBlock,
            Mesh2d(mesh),
            MeshMaterial2d::<ColorMaterial>(material),
            EditorGhostBlock,
            ChildOf(level.entity()),
        ));
    }

    pub fn update(
        mut commands: Commands,
        cursor_pos: Res<EditorCursorPos>,
        mut existing_ghosts: Query<(Entity, &mut Position), With<EditorGhostBlock>>,
    ) {
        let Some(cursor_pos) = **cursor_pos else {
            Self::despawn_internal(&mut commands, existing_ghosts.iter().map(|x| x.0));
            return;
        };

        for (_, mut pos) in existing_ghosts.iter_mut() {
            *pos = cursor_pos.tile_aligned();
        }
    }

    pub fn despawn(mut commands: Commands, existing_ghosts: Query<Entity, With<EditorGhostBlock>>) {
        Self::despawn_internal(&mut commands, existing_ghosts.iter());
    }

    fn despawn_internal(commands: &mut Commands, existing_ghosts: impl Iterator<Item = Entity>) {
        for entity in existing_ghosts {
            commands.entity(entity).despawn();
        }
    }
}

component!(
    /// A marker for levels that have had these observers registered.
    pub struct PlaceTilesObserved;
);

pub fn observe(
    mut commands: Commands,
    levels: Query<Entity, (With<LevelParent>, Without<PlaceTilesObserved>)>,
) {
    for level in levels {
        commands
            .entity(level)
            .observe(brush::spawn_ghost_block.run_in_state(ToolState::Tiles))
            .observe(brush::start_placing_blocks.run_in_state(ToolState::Tiles))
            .observe(brush::move_place_blocks.run_in_state(ToolState::Tiles))
            .insert(PlaceTilesObserved);
    }
}
