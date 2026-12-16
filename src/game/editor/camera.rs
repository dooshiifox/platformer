use crate::prelude::*;

pub fn start_panning(event: On<PointerPress>, mut state: ResMut<NextState<EditState>>) {
    if event.button != PointerButton::Middle {
        return;
    }

    state.set(EditState::Panning);
}
pub fn pan_camera(
    event: On<PointerMove>,
    mut ui: Single<&mut Transform, With<crate::ui::Ui>>,
    camera: Single<(&Camera, &GlobalTransform)>,
) {
    let distance = viewport_distance_to_worldspace_distance(camera.0, camera.1, event.delta);
    ui.translation.x -= distance.x;
    ui.translation.y -= distance.y;
}
pub fn stop_panning(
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
