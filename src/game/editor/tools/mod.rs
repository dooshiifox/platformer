// Tile tools
//  - Brush
//  - Bucket
//  - Line
//  - Rectangle
//  - Select
//    - Delete
//    - Cut
//    - Copy
//    - Move
//    - Flip
//  - Paste
// Entity tools
//  - Place
//  - Select
//    - Delete
//    - Cut
//    - Copy
//    - Move
//    - Multiselect
//    - Edit
//  - Paste
// Room tools
//  - Create
//  - Select
//    - Resize
//    - Move
//    - Delete

use bevy::{
    input_focus::tab_navigation::TabIndex,
    picking::hover::Hovered,
    ui_widgets::{RadioButton, RadioGroup},
};

use crate::{prelude::*, state::ToolState};

pub mod cursor;
pub mod entities;
pub mod rooms;
pub mod tiles;

pub struct ToolsPlugin;
impl Plugin for ToolsPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            cursor::EditorCursorPlugin,
            tiles::TilesPlugin,
            entities::EntitiesPlugin,
            rooms::RoomsPlugin,
        ))
        .add_systems(OnEnterEditor, EditorUi::spawn)
        .add_systems(
            Update,
            (EditorUi::keypress, MainTool::update).run_in_editor(),
        )
        .add_systems(OnExitEditor, EditorUi::despawn);
    }
}

// const BG_COLOR: Color = Color::oklcha(0.12, 0.02, 210., 1.);
const BG_COLOR: Color = Color::oklcha(0.89, 0.02, 240., 1.);

component!(
    /// A marker for the root of the editor UI.
    pub struct EditorUi;
);
impl EditorUi {
    fn spawn(mut commands: Commands) {
        commands.spawn_scene(bsn! {
            #EditorUiRoot
            EditorUi
            Node {
                position_type: PositionType::Absolute,
                flex_direction: FlexDirection::Column,
                right: px(0),
                top: px(0),
                bottom: px(0),
                min_width: px(320),
                max_width: px(320),
            }
            BackgroundColor(BG_COLOR)
            Children [
                #ToolRadioButtonGroup
                Node {
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    column_gap: px(12),
                    padding: UiRect::vertical(px(12))
                }
                RadioGroup
                TabIndex
                on(|
                    ev: On<bevy::ui_widgets::ValueChange<Entity>>,
                    buttons: Query<(Entity, &MainTool)>,
                    mut state: ResMut<NextState<ToolState>>
                | {
                    let selected = buttons.get(ev.value).unwrap().1;
                    state.set(selected.state)
                })
                Children [
                    #TilesButton
                    MainTool {
                        state: ToolState::Tiles,
                        standard: "editor_btn_tiles.png",
                        hover: "editor_btn_tiles_hover.png",
                        active: "editor_btn_tiles_active.png"
                    }
                    --
                    #EntitiesButton
                    MainTool {
                        state: ToolState::Entities,
                        standard: "editor_btn_entities.png",
                        hover: "editor_btn_entities_hover.png",
                        active: "editor_btn_entities_active.png"
                    }
                    --
                    #RoomsButton
                    MainTool {
                        state: ToolState::Rooms,
                        standard: "editor_btn_rooms.png",
                        hover: "editor_btn_rooms_hover.png",
                        active: "editor_btn_rooms_active.png"
                    }
                    --
                    #SelectButton
                    MainTool {
                        state: ToolState::Select,
                        standard: "editor_btn_select.png",
                        hover: "editor_btn_select_hover.png",
                        active: "editor_btn_select_active.png"
                    }
                ]
            ]
        });
    }

    fn keypress(keyboard: Res<ButtonInput<KeyCode>>, mut state: ResMut<NextState<ToolState>>) {
        if keyboard.just_pressed(KeyCode::Digit1) {
            state.set(ToolState::Tiles);
        } else if keyboard.just_pressed(KeyCode::Digit2) {
            state.set(ToolState::Entities);
        } else if keyboard.just_pressed(KeyCode::Digit3) {
            state.set(ToolState::Rooms);
        } else if keyboard.just_pressed(KeyCode::Digit4) {
            state.set(ToolState::Select);
        }
    }

    fn despawn(mut commands: Commands, ui: Query<Entity, With<Self>>) {
        for entity in ui {
            commands.entity(entity).despawn();
        }
    }
}

/// A radio button indicating a main tool type to be selected
#[derive(Component, Reflect, Clone, Debug, Default, PartialEq, Eq, Hash, FromTemplate)]
#[require(
    Node {
        width: px(64),
        height: px(64),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..default()
    },
    Hovered,
    RadioButton
)]
#[component(on_add)]
pub struct MainTool {
    state: ToolState,
    standard: Handle<Image>,
    hover: Handle<Image>,
    active: Handle<Image>,
}
impl MainTool {
    fn on_add(mut world: bevy::ecs::world::DeferredWorld, ctx: bevy::ecs::lifecycle::HookContext) {
        let standard = world
            .entity(ctx.entity)
            .get::<Self>()
            .unwrap()
            .standard
            .clone();
        world.commands().entity(ctx.entity).insert(ImageNode {
            image: standard,
            ..default()
        });
    }

    fn update(
        state: Res<State<ToolState>>,
        mut buttons: Query<(&mut ImageNode, &MainTool, &Hovered)>,
    ) {
        for (mut img, tool, hovered) in buttons.iter_mut() {
            // also tried checking for `pressed` but it didnt look good with
            // multiple things being pressed down like that
            let active = state.get() == &tool.state;
            let hovered = hovered.get();

            let next = if active {
                &tool.active
            } else if hovered {
                &tool.hover
            } else {
                &tool.standard
            };
            if &img.image != next {
                img.image = next.clone();
            }
        }
    }
}
