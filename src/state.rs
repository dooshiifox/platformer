use bevy::ecs::schedule::ScheduleConfigs;

use crate::{level::Level, prelude::*};

#[derive(Clone, PartialEq, Eq, Hash, Debug, Default, States)]
pub enum GameState {
    #[default]
    MainMenu,
    Level {
        id: Identifier,
        handle: Handle<Level>,
    },
}

pub const ON_ENTER_LEVEL: OnEnter<InLevel> = OnEnter(InLevel);

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct InLevel;
impl ComputedStates for InLevel {
    type SourceStates = GameState;

    fn compute(sources: GameState) -> Option<Self> {
        match sources {
            GameState::Level { .. } => Some(InLevel),
            _ => None,
        }
    }
}

pub trait RunInState<
    T: bevy::ecs::schedule::Schedulable<
            Metadata = bevy::ecs::schedule::GraphInfo,
            GroupMetadata = bevy::ecs::schedule::Chain,
        >,
    Marker,
>: IntoScheduleConfigs<T, Marker> + Sized
{
    fn run_in_level(self) -> ScheduleConfigs<T> {
        self.run_if(in_state(InLevel))
    }

    fn run_in_menu(self) -> ScheduleConfigs<T> {
        self.run_if(in_state(GameState::MainMenu))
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
