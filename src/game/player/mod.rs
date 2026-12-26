pub mod event;
pub mod grapple;

use bevy::input::common_conditions::input_just_pressed;

use crate::{
    game::player::{event::JumpEvent, grapple::Grappling},
    prelude::*,
};

pub struct PlayerPlugin;
impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(grapple::GrapplePlugin)
            .insert_resource(RespawnTimer::default())
            .add_systems(
                OnLevelLoaded,
                Player::spawn.after(super::level::spawn_level),
            )
            .add_systems(
                PreUpdate,
                (
                    Player::respawn_player_on_keypress
                        .run_if(input_just_pressed(KeyCode::KeyR))
                        .run_in_level_physics(),
                    PlayerInput::update_input,
                )
                    .run_in_level_physics()
                    .after(bevy::input::InputSystems),
            )
            .add_systems(
                FixedUpdate,
                (
                    PlayerInput::tick.before(PlayerInput::update_coyote),
                    RespawnTimer::tick.before(Player::respawn_killed_players),
                    Player::update_grounded,
                    PlayerInput::update_coyote
                        .after(Player::update_grounded)
                        .before(Player::move_player),
                    Player::move_player,
                    Player::apply_gravity.after(Player::move_player),
                    PlayerInput::update_jump_height
                        .after(Player::apply_gravity)
                        .after(Player::move_player)
                        .before(Player::collide),
                    Player::remove_contact_events.before(Player::collide),
                    Player::collide,
                    Player::kill_player.after(Player::collide),
                    Player::respawn_killed_players.after(Player::kill_player),
                )
                    .run_in_level_physics(),
            );
    }
}

const JUMP_KEYS: [KeyCode; 1] = [KeyCode::KeyS];
const LEFT_KEYS: [KeyCode; 1] = [KeyCode::KeyH];
const RIGHT_KEYS: [KeyCode; 1] = [KeyCode::KeyE];

const ACCELERATION: f32 = 1000.;
const MAX_SPEED: f32 = 90.;
const DECELERATION: f32 = 400.;
const AIR_ACCELERATION_FACTOR: f32 = 0.65;
const AIR_ACCELERATION_FACTOR_FAST: f32 = 0.3;
const JUMP_VELOCITY: f32 = 105.;
const JUMP_HEIGHT_DURATION: Duration = Duration::from_millis(200);
const JUMP_HEIGHT_CEILING_PUNISHMENT: Duration = Duration::from_millis(60);
const BUFFERED_JUMP_DURATION: Duration = Duration::from_millis(150);
const COYOTE_DURATION: Duration = Duration::from_millis(100);
const GRAVITY: f32 = -900.;
const TERMINAL_VELOCITY: f32 = -160.;
const RESPAWN_DURATION: Duration = Duration::from_millis(400);

component!(
    /// The current player.
    #[require(PlayerInput, Collider::rectangle(TILE_SIZE_F, TILE_SIZE_F * 1.5), LinearVelocity, Position::new(vec2(0., -22.)), Depth::Player)]
    pub struct Player;
);
/// Present if the player is grounded
#[derive(Component, Reflect, Debug)]
pub struct Grounded {
    material: Identifier,
}

resource!(
    /// How long until the player respawns
    pub struct RespawnTimer(pub Timer);
);
impl Default for RespawnTimer {
    fn default() -> Self {
        let mut timer = Timer::new(RESPAWN_DURATION, TimerMode::Once);
        timer.finish();
        Self(timer)
    }
}
impl RespawnTimer {
    fn tick(mut this: ResMut<RespawnTimer>, time: Res<Time<Fixed>>) {
        this.tick(time.delta());
    }
}

#[derive(Component, Reflect, Clone)]
pub struct PlayerInput {
    /// If not finished, a jump is ready to be consumed.
    pub buffered_jump_timer: Timer,
    /// How long after leaving a platform the player is allowed to jump for.
    pub coyote_timer: Timer,
    /// How long the player has a constant jump velocity for. The moment
    /// they release the jump button, this gets reset and they no longer
    /// keep moving up at a fixed speed
    pub jump_height_timer: Timer,
    /// From -1.0 (left) to 1.0 (right)
    pub horizontal_direction: f32,
}
impl Default for PlayerInput {
    fn default() -> Self {
        let mut buffered_jump_timer = Timer::new(BUFFERED_JUMP_DURATION, TimerMode::Once);
        buffered_jump_timer.finish();

        let mut coyote_timer = Timer::new(COYOTE_DURATION, TimerMode::Once);
        coyote_timer.finish();

        let mut jump_height_timer = Timer::new(JUMP_HEIGHT_DURATION, TimerMode::Once);
        jump_height_timer.finish();

        Self {
            buffered_jump_timer,
            coyote_timer,
            jump_height_timer,
            horizontal_direction: 0.,
        }
    }
}
impl PlayerInput {
    pub fn tick(mut query: Query<&mut PlayerInput>, time: Res<Time<Fixed>>) {
        for mut q in &mut query {
            q.buffered_jump_timer.tick(time.delta());
            q.coyote_timer.tick(time.delta());
            q.jump_height_timer.tick(time.delta());
        }
    }

    pub fn update_input(mut query: Query<&mut PlayerInput>, keyboard: Res<ButtonInput<KeyCode>>) {
        for mut q in &mut query {
            if keyboard.any_just_pressed(JUMP_KEYS) {
                q.buffered_jump_timer.reset();
            } else if !keyboard.any_pressed(JUMP_KEYS) {
                q.buffered_jump_timer.finish();
            }

            let left = keyboard.any_pressed(LEFT_KEYS);
            let right = keyboard.any_pressed(RIGHT_KEYS);
            q.horizontal_direction = (right as i8 - left as i8) as f32;
        }
    }

    pub fn update_coyote(mut query: Query<&mut PlayerInput, With<Grounded>>) {
        for mut q in &mut query {
            q.coyote_timer.reset();
        }
    }

    pub fn update_jump_height(
        mut players: Query<(
            &mut LinearVelocity,
            &mut PlayerInput,
            &GlobalPosition,
            &Collider,
        )>,
        collide_checker: WillCollide<With<SolidCollision>>,
        keyboard: Res<ButtonInput<KeyCode>>,
    ) {
        for (mut velocity, mut input, pos, collider) in &mut players {
            if input.jump_height_timer.is_finished() {
                continue;
            }

            if keyboard.any_pressed(JUMP_KEYS) {
                velocity.y = JUMP_VELOCITY.max(velocity.y);

                let is_against_ceiling = collide_checker.will_collide(vec2(0., 1.), *pos, collider);
                if is_against_ceiling {
                    input.jump_height_timer.tick(JUMP_HEIGHT_CEILING_PUNISHMENT);
                }
            } else {
                input.jump_height_timer.finish();
            }
        }
    }
}

impl Player {
    pub fn spawn(
        mut commands: Commands,
        mut meshes: ResMut<Assets<Mesh>>,
        mut materials: ResMut<Assets<ColorMaterial>>,
    ) {
        let scene = bsn! {
            #Player
            Player
            Mesh2d({ meshes.add(bevy::prelude::Rectangle::new(TILE_SIZE_F, TILE_SIZE_F * 1.5)) })
            MeshMaterial2d::<ColorMaterial>({ materials.add(Color::srgb(0., 1., 0.)) })
            on(Self::respawn_player)
            on(Self::jump_sound)
            on(Self::land_sound)
        };
        commands.spawn_scene(scene);
    }

    pub fn respawn_player_on_keypress(
        mut commands: Commands,
        players: Query<Entity, With<Player>>,
    ) {
        for player in players {
            commands.trigger(KillPlayer(player));
        }
    }

    /// Updates the [`Grounded`] status
    fn update_grounded(
        mut commands: Commands,
        level: LevelRes,
        query: Query<(Entity, &GlobalPosition, &Collider, Has<Grounded>), With<Player>>,
        collide_checker: WillCollide<(Without<Player>, With<SolidCollision>)>,
    ) {
        let Some(level) = level.get() else {
            return;
        };

        for (entity, pos, collider, already_grounded) in query {
            let is_grounded = collide_checker.will_collide(vec2(0., -1.), *pos, collider);

            // Update grounded state
            if is_grounded {
                let half_collider_height = collider.aabb().size.y / 2.;
                let check_pos =
                    pos.into_position() + Position::new(vec2(0., -1. - half_collider_height));
                let Some((_, room)) = level.room_at(check_pos) else {
                    continue;
                };
                let material_index = room.get(check_pos.to_tile_coords());
                let Some(material) = room.get_tile_id(material_index).cloned() else {
                    continue;
                };
                if !already_grounded {
                    commands.trigger(event::LandEvent {
                        player: entity,
                        material: material.clone(),
                        position: *pos,
                    });
                }
                commands.entity(entity).insert(Grounded { material });
            } else {
                commands.entity(entity).remove::<Grounded>();
            }
        }
    }

    pub fn move_player(
        mut commands: Commands,
        time: Res<Time<Fixed>>,
        mut players: Query<
            (
                Entity,
                &GlobalPosition,
                &mut LinearVelocity,
                &mut PlayerInput,
                Option<&Grounded>,
            ),
            (With<Player>, Without<Grappling>),
        >,
    ) {
        for (entity, position, mut velocity, mut input, grounded) in &mut players {
            let acceleration = if input.horizontal_direction == 0. {
                DECELERATION
            } else {
                ACCELERATION
            };
            let acceleration = if grounded.is_some() {
                acceleration
            } else if velocity.x > MAX_SPEED {
                // dont slow them down if theyre going fast
                acceleration * AIR_ACCELERATION_FACTOR_FAST
            } else {
                acceleration * AIR_ACCELERATION_FACTOR
            };

            let max_speed = if input.horizontal_direction == 0. {
                0.
            } else {
                MAX_SPEED * input.horizontal_direction
            };

            velocity.x = velocity
                .x
                .approach(max_speed, acceleration * time.delta_secs());

            if !input.buffered_jump_timer.is_finished() && !input.coyote_timer.is_finished() {
                input.buffered_jump_timer.finish();
                input.coyote_timer.finish();
                input.jump_height_timer.reset();
                commands.trigger(JumpEvent {
                    player: entity,
                    material: grounded.map(|x| x.material.clone()),
                    position: *position,
                });
            }
        }
    }

    pub fn apply_gravity(
        time: Res<Time<Fixed>>,
        mut players: Query<&mut LinearVelocity, (With<Player>, Without<Grappling>)>,
        keyboard: Res<ButtonInput<KeyCode>>,
    ) {
        let delta_secs = time.delta_secs();

        for mut velocity in &mut players {
            let mut gravity = GRAVITY;
            if velocity.y.abs() < 40. && keyboard.any_pressed(JUMP_KEYS) {
                gravity *= 0.5;
            }

            velocity.y = velocity
                .y
                // negative approach pushes away. we want to go towards gravity.
                .approach(TERMINAL_VELOCITY, -gravity * delta_secs);
        }
    }

    fn remove_contact_events(
        mut commands: Commands,
        event_entities: Query<Entity, With<PlayerCollisionEvent>>,
    ) {
        for entity in event_entities {
            commands.entity(entity).remove::<PlayerCollisionEvent>();
        }
    }

    fn collide(
        mut commands: Commands,
        time: Res<Time<Fixed>>,
        mut players: Query<(Entity, &mut Position, &mut LinearVelocity, &Collider), With<Player>>,
        collide_checker: WillCollide<Without<Player>>,
    ) {
        for (player, player_pos, mut lin_vel, collider) in &mut players {
            let distance = lin_vel.0 * time.delta_secs();

            collide_checker.move_distance(distance, player_pos.into_inner(), collider, |info| {
                if info.is_solid {
                    match info.direction {
                        CollisionDirection::Above | CollisionDirection::Below => lin_vel.y = 0.,
                        CollisionDirection::Left | CollisionDirection::Right => lin_vel.x = 0.,
                    };
                }

                commands.entity(info.entity).insert(PlayerCollisionEvent {
                    entity: player,
                    direction: info.direction.inverse(),
                });
            });
        }
    }

    fn kill_player(
        mut commands: Commands,
        the_killers: Query<&PlayerCollisionEvent, With<KillCollision>>,
    ) {
        for event in the_killers {
            commands.trigger(KillPlayer(event.entity));
        }
    }

    fn respawn_player(
        event: On<KillPlayer>,
        mut commands: Commands,
        mut level_state: ResMut<NextState<LevelState>>,
        mut respawn_timer: ResMut<RespawnTimer>,
    ) {
        level_state.set(LevelState::Respawning);
        commands.entity(event.0).despawn();
        respawn_timer.0.reset();
    }

    fn respawn_killed_players(
        mut commands: Commands,
        level_state: Res<State<LevelState>>,
        mut set_level_state: ResMut<NextState<LevelState>>,
        respawn_timer: Res<RespawnTimer>,
    ) {
        if level_state.get() == &LevelState::Respawning && respawn_timer.is_finished() {
            commands.run_system_cached(Self::spawn);
            set_level_state.set(LevelState::Playing);
        }
    }

    fn jump_sound(
        event: On<JumpEvent>,
        asset_server: Res<AssetServer>,
        tiles_registry: Res<Registry<Tileset>>,
        tiles: Res<Assets<Tileset>>,
        mut audio: AudioRes,
    ) {
        let Some(material) = &event.material else {
            return;
        };
        let Some(tile_handle) = tiles_registry.handle(material, &asset_server) else {
            return;
        };
        let Some(tile) = tiles.get(&tile_handle) else {
            return;
        };

        audio.play_sfx_at(&tile.sfx_jump, event.position);
    }

    fn land_sound(
        event: On<event::LandEvent>,
        asset_server: Res<AssetServer>,
        tiles_registry: Res<Registry<Tileset>>,
        tiles: Res<Assets<Tileset>>,
        mut audio: AudioRes,
    ) {
        let Some(tile_handle) = tiles_registry.handle(&event.material, &asset_server) else {
            return;
        };
        let Some(tile) = tiles.get(&tile_handle) else {
            return;
        };

        audio.play_sfx_at(&tile.sfx_land, event.position);
    }
}

#[derive(EntityEvent)]
struct KillPlayer(pub Entity);
