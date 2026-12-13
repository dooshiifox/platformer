#![allow(
    non_upper_case_globals,
    reason = "makes them look more like a systemset or run function"
)]

use bevy::ecs::schedule::ScheduleConfigs;

use crate::{game::level::Level, prelude::*};

pub struct StatePlugin;
impl Plugin for StatePlugin {
    fn build(&self, app: &mut App) {
        app.insert_state(GameState::default())
            .add_sub_state::<LevelState>()
            .add_sub_state::<EditState>();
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

#[derive(SubStates, Clone, PartialEq, Eq, Hash, Debug, Default)]
#[source(LevelState = LevelState::Editing)]
pub enum EditState {
    #[default]
    Neutral,
    PlacingBlocks(u8),
}

pub const OnLevelLoaded: OnTransition<LevelState> = OnTransition {
    exited: LevelState::Loading,
    entered: LevelState::Playing,
};
pub const OnEnterEditor: OnEnter<LevelState> = OnEnter(LevelState::Editing);
pub const OnExitEditor: OnExit<LevelState> = OnExit(LevelState::Editing);
// pub const OnLevelLoading: OnEnter<LevelState> = OnEnter(LevelState::Loading);

pub fn in_main_menu(current_state: Option<Res<State<GameState>>>) -> bool {
    matches!(
        current_state.as_ref().map(|x| x.get()),
        Some(GameState::MainMenu)
    )
}
pub fn in_level(current_state: Option<Res<State<GameState>>>) -> bool {
    matches!(
        current_state.as_ref().map(|x| x.get()),
        Some(GameState::Level { .. })
    )
}
pub fn in_level_physics(current_state: Option<Res<State<LevelState>>>) -> bool {
    matches!(
        current_state.as_ref().map(|x| x.get()),
        Some(LevelState::Playing) | Some(LevelState::Respawning)
    )
}
pub fn in_editor(current_state: Option<Res<State<LevelState>>>) -> bool {
    matches!(
        current_state.as_ref().map(|x| x.get()),
        Some(LevelState::Editing)
    )
}

pub trait RunIf<O, Marker = ()>: Sized {
    fn run_if_shared<C, CM>(self, condition: C) -> O
    where
        C: SystemCondition<CM>;

    fn run_in_menu(self) -> O {
        self.run_if_shared(in_state(GameState::MainMenu))
    }

    fn run_in_level(self) -> O {
        self.run_if_shared(in_level)
    }

    fn run_in_level_physics(self) -> O {
        self.run_if_shared(in_level_physics)
    }

    fn run_in_editor(self) -> O {
        self.run_if_shared(in_editor)
    }
}

impl<T, Q, Marker> RunIf<ScheduleConfigs<T>, Marker> for Q
where
    T: bevy::ecs::schedule::Schedulable<
            Metadata = bevy::ecs::schedule::GraphInfo,
            GroupMetadata = bevy::ecs::schedule::Chain,
        >,
    Q: IntoScheduleConfigs<T, Marker> + Sized,
{
    fn run_if_shared<C, CM>(self, condition: C) -> ScheduleConfigs<T>
    where
        C: SystemCondition<CM>,
    {
        self.run_if(condition)
    }
}

impl<E: EventPattern, M, T: bevy::ecs::system::IntoObserverSystem<E, M>>
    RunIf<bevy::ecs::observer::ObserverWithCondition<E, M, T>> for T
{
    fn run_if_shared<C, CM>(
        self,
        condition: C,
    ) -> bevy::ecs::observer::ObserverWithCondition<E, M, T>
    where
        C: SystemCondition<CM>,
    {
        self.run_if(condition)
    }
}
