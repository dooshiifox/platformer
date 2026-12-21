use std::any::TypeId;

use bevy::{
    picking::hover::Hovered,
    text::LineHeight,
    ui_widgets::{RadioButton, RadioGroup},
};

use crate::{
    game::entity::{EditorEntity, GameEntity, GameEntityRegistry},
    prelude::*,
    state::ToolState,
};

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

        app.add_systems(OnEnter(ToolState::Entities), (EntitiesUi::spawn,))
            .add_systems(
                Update,
                (EntitiesButton::update_selection,).run_in_state(ToolState::Entities),
            )
            .add_systems(OnExit(ToolState::Entities), EntitiesUi::despawn);
    }
}

component!(
    /// The entities UI
    pub struct EntitiesUi;
);
impl EntitiesUi {
    fn spawn(world: &mut World) {
        let ui_root = world
            .query_filtered::<Entity, With<super::EditorUi>>()
            .single(world)
            .unwrap();

        let list = world
            .spawn((
                EntitiesUi,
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
                ChildOf(ui_root),
            ))
            .observe(Self::on_entity_press)
            .id();

        let registry = GameEntityRegistry::read();
        for (ty, about) in registry.iter_unique_id() {
            for editor_entry in (about.editor_entries)(world) {
                EntitiesButton::spawn(world, list, ty, about, editor_entry);
            }
        }
    }

    fn on_entity_press(
        ev: On<bevy::ui_widgets::ValueChange<Entity>>,
        buttons: Query<(Entity, &EntitiesButton)>,
        mut state: ResMut<DrawnEntity>,
    ) {
        let selected = buttons.get(ev.value).unwrap().1;
        state.0 = selected.0;
        state.1 = selected.1.clone();
    }

    fn despawn(mut commands: Commands, ui: Query<Entity, With<EntitiesUi>>) {
        for entity in ui {
            commands.entity(entity).despawn();
        }
    }
}

/// A selectable tile in the UI
#[derive(Reflect, Component, Debug, PartialEq)]
pub struct EntitiesButton(TypeId, EditorEntity);
impl EntitiesButton {
    const BG: Color = Color::oklch(0.85, 0.045, 210.);
    const BG_HOVER: Color = Color::oklch(0.95, 0.020, 210.);
    const BG_ACTIVE: Color = Color::oklch(0.70, 0.040, 210.);
    const BORDER: Color = Color::oklch(0.18, 0.13, 210.);

    pub fn spawn(
        world: &mut World,
        parent: Entity,
        ty: TypeId,
        about: &crate::game::entity::GameEntityFn,
        entry: EditorEntity,
    ) {
        let button_id = world
            .spawn((
                RadioButton,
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
            .id();

        let icon_parent = world
            .spawn((
                ChildOf(button_id),
                Node {
                    height: px(40),
                    width: percent(100),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
            ))
            .id();
        (about.icon)(world, icon_parent, &entry.attrs);

        let fonts = world.resource::<TextFonts>();
        let font = fonts.body_xs();
        world.spawn((
            Text::new(entry.name.clone()),
            TextColor(Self::BORDER),
            LineHeight::RelativeToFont(1.),
            font,
            ChildOf(button_id),
        ));

        world
            .entity_mut(button_id)
            .insert(EntitiesButton(ty, entry));
    }

    pub fn update_selection(
        mut buttons: Query<(&EntitiesButton, &mut BackgroundColor, &Hovered)>,
        selected: Res<DrawnEntity>,
    ) {
        for (EntitiesButton(ty, editor_info), mut bg, hovered) in buttons.iter_mut() {
            let is_active = ty == &selected.0 && editor_info == &selected.1;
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
}

/// The tile to be drawn
#[derive(Resource, Reflect, Debug, PartialEq)]
pub struct DrawnEntity(pub TypeId, pub EditorEntity);
