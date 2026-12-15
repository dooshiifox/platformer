use std::{io::Write, num::NonZeroU8};

use bevy::{
    asset::AssetPath,
    color::palettes::css::{BLACK, WHITE_SMOKE},
    picking::hover::Hovered,
    ui_widgets::{Activate, Button, observe},
};

use crate::{
    game::level::{
        AvailableLevels, Level, LevelMetadata,
        format::Value,
        room::{Room, RoomEntity},
    },
    prelude::*,
};

pub struct MainMenuPlugin;
impl Plugin for MainMenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<LevelMetadataMessage>()
            .add_message::<LoadLevelMessage>()
            .add_systems(OnEnter(GameState::MainMenu), spawn_menu)
            .add_systems(
                Update,
                (((update_buttons, spawn_buttons).chain(), play), load_level)
                    .chain()
                    .run_in_menu(),
            );
    }
}

component!(
    /// The component thats the root of all levels
    pub struct ListOfLevels;
);

pub fn spawn_menu(mut commands: Commands, fonts: Res<TextFonts>) {
    let observer = observe(move |_activate: On<Activate>| {
        let mut level = Level {
            metadata: LevelMetadata {
                format: 1,
                id: Identifier::const_vanilla("test_level"),
                name: "Test Level".into(),
                author: "dooshii".into(),
                version: "0.0.1-alpha.0".parse().unwrap(),
                extra: default(),
            },
            rooms: default(),
        };
        level
            .metadata
            .extra
            .insert(Identifier::const_new("mod", "id"), Value::F32(0.78));
        let mut room = Room {
            name: Arc::from("test room"),
            tiles: HashMap::from_iter([(NonZeroU8::new(1).unwrap(), ":debug".parse().unwrap())]),
            #[rustfmt::skip]
            blocks: Arc::from([
                // BOTTOM OF THE LEVEL
                1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                // TOP OF THE LEVEL
            ]),
            bottom_left: TileCoords(ivec2(-20, -8)),
            size: TileCoords(ivec2(40, 20)),
            entities: default(),
            extra: default(),
        };
        room.entities.insert(
            1,
            RoomEntity {
                ty: Identifier::const_vanilla("spikes"),
                pos: vec2(0., 40.),
                attrs: default(),
            },
        );
        room.entities.insert(
            2,
            RoomEntity {
                ty: Identifier::const_vanilla("spikes"),
                pos: vec2(16., 40.),
                attrs: default(),
            },
        );
        level.rooms.insert(1, room);

        std::fs::File::create("assets/test.level")
            .unwrap()
            .write_all(&level.to_bytes())
            .unwrap();
    });

    commands.spawn((
        Name::new("MainMenuRoot"),
        Node {
            width: percent(100),
            height: percent(100),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            display: bevy::ui::Display::Flex,
            flex_direction: FlexDirection::Column,
            row_gap: px(20),
            ..default()
        },
        ListOfLevels,
        DespawnOnExit::<GameState>(GameState::MainMenu),
        children![(
            Button,
            observer,
            Hovered::default(),
            Node {
                width: px(500),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Start,
                display: bevy::ui::Display::Flex,
                flex_direction: FlexDirection::Column,
                padding: UiRect::axes(px(32.), px(16.)),
                ..default()
            },
            BackgroundColor(WHITE_SMOKE.into()),
            children![(
                Text::new("Write Example Level"),
                TextColor(BLACK.into()),
                fonts.heading()
            ),],
        )],
    ));
}

#[derive(Clone, PartialEq, Eq, Message, Reflect, Debug)]
struct LoadLevelMessage(Identifier);

#[derive(Clone, PartialEq, Eq, Message, Reflect, Debug)]
enum LevelMetadataMessage {
    New(Identifier),
    Change(Identifier),
}

fn update_buttons(
    mut level_metadata_msg: MessageWriter<LevelMetadataMessage>,
    level_list: Res<AvailableLevels>,
    levels: Res<Assets<LevelMetadata>>,
    mut previous_buttons: Local<HashMap<AssetPath<'static>, LevelMetadata>>,
) {
    for (path, metadata) in &level_list.levels {
        let Some(metadata) = levels.get(metadata) else {
            continue;
        };

        let Some(data) = previous_buttons.get_mut(path) else {
            // didnt exist last frame
            previous_buttons.insert(path.clone(), metadata.clone());
            level_metadata_msg.write(LevelMetadataMessage::New(metadata.id.clone()));
            continue;
        };

        // data differs from last frame
        if data != metadata {
            *data = metadata.clone();
            level_metadata_msg.write(LevelMetadataMessage::Change(metadata.id.clone()));
            continue;
        }

        // same as last frame -- do nothing.
    }
}

fn spawn_buttons(
    mut commands: Commands,
    mut level_metadata_msg: MessageReader<LevelMetadataMessage>,
    list_of_levels: Query<Entity, With<ListOfLevels>>,
    level_list: Res<AvailableLevels>,
    levels: Res<Assets<LevelMetadata>>,
    fonts: Res<TextFonts>,
) {
    let Some(spawn_on_entity) = list_of_levels.iter().next() else {
        warn!("no entity to spawn buttons on");
        return;
    };

    for msg in level_metadata_msg.read() {
        match msg {
            LevelMetadataMessage::New(identifier) => {
                let Some((_, _, metadata)) = level_list.get(&levels, identifier) else {
                    continue;
                };

                let id = metadata.id.clone();
                let observer = observe(
                    move |_activate: On<Activate>, mut msg: MessageWriter<LoadLevelMessage>| {
                        msg.write(LoadLevelMessage(id.clone()));
                    },
                );

                commands.entity(spawn_on_entity).with_child((
                    Button,
                    observer,
                    Hovered::default(),
                    Node {
                        width: px(500),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Start,
                        display: bevy::ui::Display::Flex,
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::axes(px(32.), px(16.)),
                        ..default()
                    },
                    BackgroundColor(WHITE_SMOKE.into()),
                    children![
                        (
                            Text::new(metadata.name.to_string()),
                            TextColor(BLACK.into()),
                            fonts.heading()
                        ),
                        (
                            Node {
                                width: percent(100),
                                justify_content: JustifyContent::SpaceBetween,
                                align_items: AlignItems::Center,
                                display: bevy::ui::Display::Flex,
                                flex_direction: FlexDirection::Row,
                                ..default()
                            },
                            children![
                                (
                                    Text::new(metadata.author.to_string()),
                                    TextColor(BLACK.into()),
                                    fonts.body_sm()
                                ),
                                (
                                    Text::new(metadata.version.to_string()),
                                    TextColor(BLACK.into()),
                                    fonts.body_sm()
                                )
                            ]
                        )
                    ],
                ));
            }
            LevelMetadataMessage::Change(identifier) => {
                info!("change to {identifier}. this is not yet done");
            }
        }
    }
}

fn play(mut msgs: MessageWriter<LoadLevelMessage>, keyboard: Res<ButtonInput<KeyCode>>) {
    if keyboard.any_pressed([KeyCode::Space, KeyCode::Enter]) {
        msgs.write(LoadLevelMessage(Identifier::const_vanilla("test_level")));
    }
}

fn load_level(
    mut msgs: MessageReader<LoadLevelMessage>,
    mut next_state: ResMut<NextState<GameState>>,
    level_list: Res<AvailableLevels>,
    levels: Res<Assets<LevelMetadata>>,
    asset_server: Res<AssetServer>,
) {
    for msg in msgs.read() {
        let Some((path, _, _)) = level_list.get(&levels, &msg.0) else {
            warn!("tried to load invalid level {}", msg.0);
            continue;
        };
        next_state.set(GameState::Level {
            id: msg.0.clone(),
            handle: asset_server.load(path),
        });
    }
}
