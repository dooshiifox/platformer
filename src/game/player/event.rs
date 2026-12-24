use crate::prelude::*;

#[derive(Clone, Reflect, EntityEvent, Debug, PartialEq)]
#[entity_event(propagate)]
pub struct JumpEvent {
    #[event_target]
    pub player: Entity,
    pub material: Option<Identifier>,
    pub position: GlobalPosition,
}

#[derive(Clone, Reflect, EntityEvent, Debug, PartialEq)]
#[entity_event(propagate)]
pub struct LandEvent {
    #[event_target]
    pub player: Entity,
    pub material: Identifier,
    pub position: GlobalPosition,
}
