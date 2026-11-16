use std::process::Command;

use crate::prelude::*;

pub fn close_game_dog(input: Res<ButtonInput<KeyCode>>, mut writer: MessageWriter<AppExit>) {
    if input.pressed(KeyCode::Backspace) && input.pressed(KeyCode::KeyW) {
        writer.write(AppExit::Success);
    }
}

pub fn game_layer_on_startup(mut commands: Commands) {
    DogKeyboard::set_layer(5);
    commands.insert_resource(DogKeyboard);
}

#[derive(Resource)]
struct DogKeyboard;

impl DogKeyboard {
    fn set_layer(layer: usize) {
        let Ok(command) = Command::new("kontroll")
            .arg("set-layer")
            .arg("--index")
            .arg(layer.to_string())
            .output()
        else {
            warn!("failed to set layer. make sure Keymapp is running with Settings > API enabled",);
            return;
        };

        if !command.status.success() {
            warn!(
                "failed to set layer. make sure Keymapp is running with Settings > API enabled\n\n{}",
                str::from_utf8(&command.stderr).unwrap_or("could not convert error to str")
            );
        }
    }
}

impl Drop for DogKeyboard {
    fn drop(&mut self) {
        Self::set_layer(0);
    }
}
