pub mod brush;
pub mod place_tile;

use bevy::{
    picking::hover::Hovered,
    text::LineHeight,
    ui_widgets::{RadioButton, RadioGroup},
};

use crate::{
    game::{
        editor::tools::cursor::EditorCursorPos,
        level::LevelParent,
        tilemap::{surroundings::SurroundingTiles, tileset::TilesetMeta},
    },
    prelude::*,
    state::ToolState,
};

pub struct TilesPlugin;
impl Plugin for TilesPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(place_tile::PlaceTilePlugin)
            .insert_resource(DrawnTile(None))
            .add_systems(OnEnterEditor, observe)
            .add_systems(
                OnEnter(ToolState::Tiles),
                (EditorGhostBlock::spawn, TilesUi::spawn),
            )
            .add_systems(
                Update,
                (
                    EditorGhostBlock::update,
                    TileButton::update_selection,
                    TileButton::update_image,
                )
                    .run_in_state(ToolState::Tiles),
            )
            .add_systems(
                OnExit(ToolState::Tiles),
                (EditorGhostBlock::despawn, TilesUi::despawn),
            )
            .add_observer(brush::stop_placing_blocks.run_in_editor());
    }
}

component!(
    /// The tiles UI
    pub struct TilesUi;
);
impl TilesUi {
    fn spawn(
        mut commands: Commands,
        root: Single<Entity, With<super::EditorUi>>,
        tilesets: Res<Registry<Tileset>>,
        fonts: Res<TextFonts>,
    ) {
        let list = commands
            .spawn((
                TilesUi,
                Node {
                    flex_grow: 1.,
                    width: percent(100),
                    overflow: Overflow::scroll_y(),
                    display: bevy::ui::Display::Grid,
                    grid_template_columns: vec![RepeatedGridTrack::minmax(
                        GridTrackRepetition::AutoFill,
                        MinTrackSizingFunction::Px(80.),
                        MaxTrackSizingFunction::Fraction(1.),
                    )],
                    grid_auto_flow: GridAutoFlow::Row,
                    column_gap: px(12),
                    row_gap: px(12),
                    padding: UiRect::axes(px(12), px(20)),
                    ..default()
                },
                RadioGroup,
                ChildOf(*root),
            ))
            .observe(Self::on_tile_press)
            .id();
        TileButton::spawn(commands.reborrow(), list, None, &fonts);
        for tileset in tilesets.iter_id() {
            let Some(tilemeta) = tilesets.get(&tileset).and_then(|(_, entry)| entry.value()) else {
                continue;
            };
            TileButton::spawn(commands.reborrow(), list, Some(tilemeta), &fonts);
        }
    }

    fn on_tile_press(
        ev: On<bevy::ui_widgets::ValueChange<Entity>>,
        buttons: Query<(Entity, &TileButton)>,
        mut state: ResMut<DrawnTile>,
    ) {
        let selected = buttons.get(ev.value).unwrap().1;
        state.0 = selected.0.clone();
    }

    fn despawn(mut commands: Commands, ui: Query<Entity, With<TilesUi>>) {
        for entity in ui {
            commands.entity(entity).despawn();
        }
    }
}
component!(
    /// A selectable tile in the UI
    pub struct TileButton(Option<Identifier>);
);
impl TileButton {
    const BG: Color = Color::oklch(0.85, 0.045, 210.);
    const BG_HOVER: Color = Color::oklch(0.95, 0.020, 210.);
    const BG_ACTIVE: Color = Color::oklch(0.70, 0.040, 210.);
    const BORDER: Color = Color::oklch(0.18, 0.13, 210.);

    pub fn spawn(
        mut commands: Commands,
        parent: Entity,
        tilemeta: Option<&TilesetMeta>,
        fonts: &TextFonts,
    ) {
        commands
            .spawn((
                RadioButton,
                TileButton(tilemeta.map(|x| x.get_id())),
                Hovered::default(),
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(6),
                    width: percent(100),
                    border: UiRect::all(px(2)),
                    aspect_ratio: Some(1.),
                    border_radius: BorderRadius::all(px(2)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(Self::BG),
                BorderColor::all(Self::BORDER),
                ChildOf(parent),
            ))
            .with_children(|spawner| {
                if tilemeta.is_some() {
                    spawner.spawn((
                        Node {
                            width: px(48),
                            height: px(48),
                            margin: UiRect::top(px(6)),
                            ..default()
                        },
                        ImageNode { ..default() },
                    ));
                } else {
                    spawner.spawn((
                        Node {
                            width: px(48),
                            height: px(48),
                            margin: UiRect::top(px(6)),
                            border: UiRect::all(px(2)),
                            ..default()
                        },
                        BorderColor::all(Self::BORDER),
                    ));
                }

                spawner.spawn((
                    Text::new(
                        tilemeta
                            .map(|x| x.name.as_str().to_string())
                            .unwrap_or("Air".into()),
                    ),
                    TextColor(Self::BORDER),
                    LineHeight::RelativeToFont(1.),
                    fonts.body_xs(),
                ));
            });
    }

    pub fn update_selection(
        mut buttons: Query<(&TileButton, &mut BackgroundColor, &Hovered)>,
        selected: Res<DrawnTile>,
    ) {
        for (TileButton(id), mut bg, hovered) in buttons.iter_mut() {
            let is_active = id == &selected.0;
            let is_hovered = hovered.get();

            if is_active {
                bg.0 = Self::BG_ACTIVE
            } else if is_hovered {
                bg.0 = Self::BG_HOVER
            } else {
                bg.0 = Self::BG
            }
        }
    }

    pub fn update_image(
        buttons: Query<(&Children, &TileButton)>,
        mut icons: Query<(Entity, &mut ImageNode)>,
        registry: Res<Registry<Tileset>>,
        tiles: Res<Assets<Tileset>>,
        asset_server: Res<AssetServer>,
    ) {
        for (children, TileButton(id)) in buttons {
            let Some(id) = id else {
                continue;
            };

            for child in children {
                let Ok((_, mut image)) = icons.get_mut(*child) else {
                    continue;
                };

                let Some(handle) = registry.handle(id, &asset_server) else {
                    continue;
                };
                let Some(tiles) = tiles.get(&handle) else {
                    continue;
                };

                let tile = tiles.get_list(SurroundingTiles::empty())[0];
                let tile_px = tile.as_vec2() * 8.;
                let tile_rect = Rect::from_corners(tile_px, tile_px + vec2(8., 8.));
                let img_handle = &tiles.sprite;
                if &image.image == img_handle && image.rect.is_some_and(|rect| rect == tile_rect) {
                    continue;
                };
                image.image = img_handle.clone();
                image.rect = Some(tile_rect);
            }
        }
    }
}

resource!(
    /// The tile to be drawn
    pub struct DrawnTile(pub Option<Identifier>);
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
