use std::sync::mpsc;

use crate::prelude::*;

pub fn close_game_dog(input: Res<ButtonInput<KeyCode>>, mut writer: MessageWriter<AppExit>) {
    if input.pressed(KeyCode::Backspace) && input.pressed(KeyCode::KeyW) {
        writer.write(AppExit::Success);
    }
}

pub fn game_layer_on_startup(mut commands: Commands) {
    match zsars::Keyboard::connect_to_any() {
        Ok(Some(keyboard)) => {
            let (send, recv) = mpsc::channel();
            std::thread::spawn(move || {
                while let Ok(value) = recv.recv() {
                    keyboard.write(value).unwrap();
                }
            });
            let dkb = DogKeyboard(send);
            dkb.set_layer(5);
            commands.insert_resource(dkb);
        }
        Ok(None) => warn!("Couldn't find a ZSA keyboard"),
        Err(err) => warn!("Couldn't connect to a ZSA keyboard: {err}"),
    }
}

#[derive(Resource)]
struct DogKeyboard(mpsc::Sender<zsars::Command>);

impl DogKeyboard {
    fn set_layer(&self, layer: u8) {
        self.0
            .send(zsars::Command::SetLayer {
                layer,
                activate_layer: true,
            })
            .unwrap();
    }
}

impl Drop for DogKeyboard {
    fn drop(&mut self) {
        self.set_layer(0);
    }
}
