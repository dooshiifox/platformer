use bevy::{
    picking::hover::Hovered,
    text::LineHeight,
    ui_widgets::{RadioButton, RadioGroup},
};

use crate::{
    game::{editor::tools::EditorUi, level::room::Room},
    prelude::*,
};

component!(
    /// The rooms UI
    pub struct RoomsUi;
);
impl RoomsUi {
    pub(super) fn spawn(
        mut commands: Commands,
        ui_root: Single<Entity, With<EditorUi>>,
        level: LevelRes,
        fonts: Res<TextFonts>,
    ) {
        let list = commands
            .spawn((
                RoomsUi,
                Node {
                    flex_grow: 1.,
                    width: percent(100),
                    overflow: Overflow::scroll_y(),
                    display: bevy::ui::Display::Flex,
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::axes(px(12), px(20)),
                    ..default()
                },
                RadioGroup,
                ChildOf(ui_root.entity()),
            ))
            .observe(Self::on_entity_press)
            .id();

        let Some(level) = level.get() else {
            return;
        };
        for (id, room) in &level.rooms {
            RoomsButton::spawn(commands.reborrow(), list, *id, room, &fonts);
        }
    }

    fn on_entity_press(
        ev: On<bevy::ui_widgets::ValueChange<Entity>>,
        buttons: Query<(Entity, &RoomsButton)>,
        mut state: ResMut<super::SelectedRoom>,
        level: LevelRes,
        mut camera: Single<&mut Transform, With<crate::ui::Ui>>,
        // mut zoom: ResMut<crate::ui::Zoom>,
    ) {
        let selected = buttons.get(ev.value).unwrap().1;
        let Some(room) = level.get().and_then(|l| l.rooms.get(&selected.0)) else {
            return;
        };
        state.0 = Some(selected.0);

        let room_rect = room.rect();
        let cam_center = room_rect.center().to_pixel();
        camera.translation.x = cam_center.x;
        camera.translation.y = cam_center.y;
        // todo: update the zoom
    }

    pub(super) fn despawn(mut commands: Commands, ui: Query<Entity, With<RoomsUi>>) {
        for entity in ui {
            commands.entity(entity).despawn();
        }
    }
}

component!(
    /// The rooms UI
    pub struct RoomsButton(RoomId);
);
impl RoomsButton {
    const BG: Color = Color::oklcha(0.8, 0.02, 240., 1.);
    const BG_HOVER: Color = Color::oklcha(0.95, 0.02, 240., 1.);
    const BG_ACTIVE: Color = Color::oklcha(0.7, 0.02, 240., 1.);
    const TEXT: Color = Color::oklcha(0.1, 0.02, 240., 1.);

    fn spawn(mut commands: Commands, parent: Entity, id: RoomId, room: &Room, fonts: &TextFonts) {
        commands
            .spawn((
                RoomsButton(id),
                RadioButton,
                Hovered::default(),
                Node {
                    flex_direction: FlexDirection::Row,
                    row_gap: px(8),
                    align_items: AlignItems::Center,
                    padding: UiRect::axes(px(12), px(4)),
                    border_radius: BorderRadius::all(px(2)),
                    ..default()
                },
                ChildOf(parent),
            ))
            .with_children(|spawner| {
                spawner.spawn((
                    Text::new(room.name.as_str()),
                    LineHeight::RelativeToFont(1.3),
                    TextColor(Self::TEXT),
                    fonts.body_sm(),
                ));
            });
    }

    pub fn update_selection(
        mut buttons: Query<(&Self, &mut BackgroundColor, &Hovered)>,
        selected: Res<super::SelectedRoom>,
    ) {
        for (Self(room_id), mut bg, hovered) in buttons.iter_mut() {
            let is_active = Some(*room_id) == selected.0;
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
