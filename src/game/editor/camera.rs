use crate::{game::level::LevelParent, prelude::*};

pub struct CameraEditorPlugin;
impl Plugin for CameraEditorPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ZoomEnteringEditor(1.))
            .add_systems(OnEnterEditor, (add_observers, ZoomEnteringEditor::on_enter))
            .add_systems(OnExitEditor, ZoomEnteringEditor::on_exit)
            .add_observer(stop_panning.run_in_editor());
    }
}

resource!(
    /// The zoom of the level entering the level editor.
    /// We want to preserve this so we can load back to it upon leaving it.
    pub struct ZoomEnteringEditor(pub f32);
);
impl ZoomEnteringEditor {
    fn on_enter(zoom: Res<crate::ui::Zoom>, mut this: ResMut<Self>) {
        **this = **zoom;
    }
    fn on_exit(mut zoom: ResMut<crate::ui::Zoom>, this: Res<Self>) {
        **zoom = **this;
    }
}

component!(
    /// Marks a level component as having the required observers.
    pub struct HasCameraEditorObservers;
);

fn add_observers(
    mut commands: Commands,
    levels: Query<Entity, (With<LevelParent>, Without<HasCameraEditorObservers>)>,
) {
    for level in levels {
        commands
            .entity(level)
            .observe(start_panning.run_in_editor())
            .observe(
                pan_camera
                    .run_in_editor()
                    .run_if(in_state(EditState::Panning)),
            )
            .observe(zoom_camera.run_in_editor())
            .insert(HasCameraEditorObservers);
    }
}

fn start_panning(event: On<PointerPress>, mut state: ResMut<NextState<EditState>>) {
    if event.button != PointerButton::Middle {
        return;
    }

    state.set(EditState::Panning);
}
fn pan_camera(
    event: On<PointerMove>,
    mut ui: Single<&mut Transform, With<crate::ui::Ui>>,
    camera: Single<(&Camera, &GlobalTransform)>,
) {
    let distance = viewport_distance_to_worldspace_distance(camera.0, camera.1, event.delta);
    ui.translation.x -= distance.x;
    ui.translation.y -= distance.y;
}
fn stop_panning(
    event: On<PointerRelease>,
    current_state: Res<State<EditState>>,
    mut next_state: ResMut<NextState<EditState>>,
) {
    if event.button != PointerButton::Middle {
        return;
    }
    if !matches!(current_state.get(), EditState::Panning) {
        return;
    }
    next_state.set(EditState::Neutral);
}

fn zoom_camera(event: On<PointerScroll>, mut zoom: ResMut<crate::ui::Zoom>) {
    let base: f32 = match event.unit {
        bevy::input::mouse::MouseScrollUnit::Line => 1.1,
        bevy::input::mouse::MouseScrollUnit::Pixel => 1.01,
    };

    let target = zoom.0 * base.powf(-event.y);
    if target < 0.2 || target > 25. {
        return;
    }
    zoom.0 = target;
}

fn viewport_distance_to_worldspace_distance(
    camera: &Camera,
    transform: &GlobalTransform,
    viewport_distance: Vec2,
) -> Vec2 {
    let target_rect = camera.logical_viewport_rect().unwrap();
    let rect_relative = viewport_distance / target_rect.size() * 2.;
    let mut ndc = rect_relative;
    ndc.y = -ndc.y;
    camera.ndc_to_world(transform, ndc.extend(1.)).unwrap().xy() - transform.translation().xy()
}
