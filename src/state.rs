use bevy::ecs::schedule::ScheduleConfigs;

use crate::{game::level::Level, prelude::*};

pub struct StatePlugin;
impl Plugin for StatePlugin {
    fn build(&self, app: &mut App) {
        app.insert_state(GameState::default())
            .add_sub_state::<LevelState>();
    }
}

#[derive(Clone, PartialEq, Eq, Hash, Debug, Default, States)]
pub enum GameState {
    #[default]
    MainMenu,
    Level {
        id: Identifier,
        handle: Handle<Level>,
    },
}

#[derive(SubStates, Clone, PartialEq, Eq, Hash, Debug, Default)]
#[source(GameState = GameState::Level { .. })]
pub enum LevelState {
    #[default]
    Loading,
    Playing,
    Respawning,
    Editing,
}

#[allow(non_upper_case_globals, reason = "makes it look more like a systemset")]
pub const OnLevelLoaded: OnTransition<LevelState> = OnTransition {
    exited: LevelState::Loading,
    entered: LevelState::Playing,
};
// #[allow(non_upper_case_globals)]
// pub const OnLevelLoading: OnEnter<LevelState> = OnEnter(LevelState::Loading);

pub trait RunInState<
    T: bevy::ecs::schedule::Schedulable<
            Metadata = bevy::ecs::schedule::GraphInfo,
            GroupMetadata = bevy::ecs::schedule::Chain,
        >,
    Marker,
>: IntoScheduleConfigs<T, Marker> + Sized
{
    fn run_in_level(self) -> ScheduleConfigs<T> {
        self.run_if(|current_state: Option<Res<State<GameState>>>| {
            matches!(
                current_state.as_ref().map(|x| x.get()),
                Some(GameState::Level { .. })
            )
        })
    }

    fn run_in_level_physics(self) -> ScheduleConfigs<T> {
        self.run_if(|current_state: Option<Res<State<LevelState>>>| {
            matches!(
                current_state.as_ref().map(|x| x.get()),
                Some(LevelState::Playing) | Some(LevelState::Respawning)
            )
        })
    }

    fn run_in_menu(self) -> ScheduleConfigs<T> {
        self.run_if(in_state(GameState::MainMenu))
    }

    fn run_in_editor(self) -> ScheduleConfigs<T> {
        self.run_if(in_state(LevelState::Editing))
    }
}

impl<
    Q,
    T: bevy::ecs::schedule::Schedulable<
            Metadata = bevy::ecs::schedule::GraphInfo,
            GroupMetadata = bevy::ecs::schedule::Chain,
        >,
    Marker,
> RunInState<T, Marker> for Q
where
    Q: IntoScheduleConfigs<T, Marker> + Sized,
{
}
