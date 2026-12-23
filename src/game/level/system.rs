use crate::prelude::*;

#[derive(SystemParam)]
pub struct LevelRes<'w> {
    pub state: Res<'w, State<GameState>>,
    pub levels: Res<'w, Assets<Level>>,
}
impl<'w> LevelRes<'w> {
    pub fn handle(&self) -> Option<Handle<Level>> {
        self.state.level()
    }

    pub fn get(&self) -> Option<&Level> {
        self.get_handle(&self.handle()?)
    }

    pub fn get_handle(&self, handle: impl Into<AssetId<Level>>) -> Option<&Level> {
        self.levels.get(handle)
    }
}

#[derive(SystemParam)]
pub struct LevelResMut<'w> {
    pub state: Res<'w, State<GameState>>,
    pub levels: ResMut<'w, Assets<Level>>,
}
impl<'w> LevelResMut<'w> {
    pub fn handle(&self) -> Option<Handle<Level>> {
        self.state.level()
    }

    pub fn get(&self) -> Option<&Level> {
        self.get_handle(&self.handle()?)
    }

    pub fn get_handle(&self, handle: impl Into<AssetId<Level>>) -> Option<&Level> {
        self.levels.get(handle)
    }

    pub fn get_mut(&mut self) -> Option<bevy::asset::AssetMut<'_, Level>> {
        self.get_mut_handle(&self.handle()?)
    }

    pub fn get_mut_handle(
        &mut self,
        handle: impl Into<AssetId<Level>>,
    ) -> Option<bevy::asset::AssetMut<'_, Level>> {
        self.levels.get_mut(handle)
    }
}
