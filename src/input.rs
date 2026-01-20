use egor::{
    app::egui::{Context, CursorIcon},
    input::{Input, KeyCode, MouseButton},
    math::Vec2,
};

use crate::{Command, State};

#[derive(Clone, Copy)]
pub enum DragMode {
    None,
    Translate { start_pos: Vec2, mouse_start: Vec2 },
    Rotate { center: Vec2, start_angle: f32 },
    Pan { start_cam: Vec2, mouse_start: Vec2 },
}

pub fn handle_mouse_press(state: &mut State, input: &Input, mouse_world: Vec2) {
    if input.mouse_pressed(MouseButton::Left) {
        let clicked = state
            .objects
            .iter()
            .filter(|o| o.contains_point(mouse_world))
            .max_by_key(|o| o.z)
            .map(|o| o.id);

        if let Some(id) = clicked {
            state.selected = Some(id);
            if let Some(o) = state.objects.iter().find(|obj| obj.id == id) {
                state.drag_mode = DragMode::Translate {
                    start_pos: o.pos,
                    mouse_start: mouse_world,
                };
            }
        } else {
            state.selected = None;
            state.drag_mode = DragMode::Pan {
                start_cam: state.camera_pos,
                mouse_start: mouse_world,
            };
        }
    }

    if input.mouse_pressed(MouseButton::Right) {
        if let Some(id) = state.selected {
            if let Some(o) = state.objects.iter().find(|obj| obj.id == id) {
                let angle = (mouse_world - o.pos).y.atan2((mouse_world - o.pos).x);
                state.drag_mode = DragMode::Rotate {
                    center: o.pos,
                    start_angle: angle - o.rotation,
                };
            }
        }
    }
}

pub fn handle_mouse_drag(state: &mut State, input: &Input, mouse_world: Vec2) {
    if !input.mouse_held(MouseButton::Left) && !input.mouse_held(MouseButton::Right) {
        return;
    }

    match state.drag_mode {
        DragMode::Pan {
            start_cam,
            mouse_start,
        } => {
            state.camera_pos = start_cam - (mouse_world - mouse_start);
        }
        _ => {
            if let Some(id) = state.selected {
                let drag_mode = state.drag_mode;

                if let Some(o) = state.find_mut(id) {
                    match drag_mode {
                        DragMode::Translate {
                            start_pos,
                            mouse_start,
                        } => {
                            o.pos = start_pos + (mouse_world - mouse_start);
                        }
                        DragMode::Rotate {
                            center,
                            start_angle,
                        } => {
                            let angle = (mouse_world - center).y.atan2((mouse_world - center).x);
                            o.rotation = angle - start_angle;
                        }
                        _ => {}
                    }
                }
            }
        }
    }
}

pub fn handle_mouse_release(state: &mut State, input: &Input, mouse_world: Vec2) {
    if !input.mouse_released(MouseButton::Left) && !input.mouse_released(MouseButton::Right) {
        return;
    }

    if let Some(id) = state.selected {
        match state.drag_mode {
            DragMode::Translate { start_pos, .. } => {
                if let Some(o) = state.objects.iter().find(|obj| obj.id == id) {
                    if start_pos != o.pos {
                        state.undo.push(Command::Move {
                            id,
                            from: start_pos,
                            to: o.pos,
                        });
                        state.redo.clear();
                    }
                }
            }
            DragMode::Rotate {
                start_angle,
                center,
            } => {
                if let Some(o) = state.objects.iter().find(|obj| obj.id == id) {
                    let orig_rot =
                        (mouse_world - center).y.atan2((mouse_world - center).x) - start_angle;
                    if (orig_rot - o.rotation).abs() > 0.01 {
                        state.undo.push(Command::Rotate {
                            id,
                            from: orig_rot - (o.rotation - orig_rot),
                            to: o.rotation,
                        });
                        state.redo.clear();
                    }
                }
            }
            _ => {}
        }
    }
    state.drag_mode = DragMode::None;
}

pub fn handle_scroll(state: &mut State, input: &Input) {
    let wheel = input.mouse_scroll();
    if wheel == 0.0 {
        return;
    }

    if let Some(id) = state.selected {
        let old_scale = state.objects.iter().find(|o| o.id == id).map(|o| o.scale);

        if let Some(o) = state.find_mut(id) {
            o.scale = (o.scale + wheel * 0.1).max(0.1).min(5.0);
        }

        if let (Some(old), Some(o)) = (old_scale, state.objects.iter().find(|o| o.id == id)) {
            if (old - o.scale).abs() > 0.001 {
                state.undo.push(Command::Scale {
                    id,
                    from: old,
                    to: o.scale,
                });
                state.redo.clear();
            }
        }
    } else {
        state.camera_zoom = (state.camera_zoom + wheel * 0.1).max(0.1).min(10.0);
    }
}

pub fn handle_keyboard(state: &mut State, input: &Input) {
    if input.key_pressed(KeyCode::Delete) {
        state.delete_selected();
    }

    handle_arrow_keys(state, input);
    handle_undo_redo(state, input);
}

fn handle_arrow_keys(state: &mut State, input: &Input) {
    let move_speed = 5.0;
    let mut movement = Vec2::ZERO;

    if input.key_held(KeyCode::ArrowLeft) {
        movement.x -= move_speed;
    }
    if input.key_held(KeyCode::ArrowRight) {
        movement.x += move_speed;
    }
    if input.key_held(KeyCode::ArrowUp) {
        movement.y -= move_speed;
    }
    if input.key_held(KeyCode::ArrowDown) {
        movement.y += move_speed;
    }

    if movement != Vec2::ZERO {
        if let Some(id) = state.selected {
            if let Some(o) = state.find_mut(id) {
                o.pos += movement;
            }
        } else {
            state.camera_pos += movement;
        }
    }
}

fn handle_undo_redo(state: &mut State, input: &Input) {
    if input.key_held(KeyCode::ControlLeft) && input.key_pressed(KeyCode::KeyZ) {
        if let Some(cmd) = state.undo.pop() {
            state.exec(cmd.clone(), false);
            state.redo.push(cmd);
        }
    }
    if input.key_held(KeyCode::ControlLeft) && input.key_pressed(KeyCode::KeyY) {
        if let Some(cmd) = state.redo.pop() {
            state.exec(cmd.clone(), true);
            state.undo.push(cmd);
        }
    }
}

pub fn update_cursor(state: &State, egui_ctx: &Context, mouse_world: Vec2) -> CursorIcon {
    if egui_ctx.wants_pointer_input() {
        return CursorIcon::Default;
    }

    match state.drag_mode {
        DragMode::Rotate { .. } => CursorIcon::Crosshair,
        DragMode::Translate { .. } => CursorIcon::Move,
        DragMode::Pan { .. } => CursorIcon::Grab,
        DragMode::None => {
            let hovered = state
                .objects
                .iter()
                .filter(|o| o.contains_point(mouse_world))
                .max_by_key(|o| o.z)
                .is_some();

            if hovered {
                CursorIcon::PointingHand
            } else {
                CursorIcon::Default
            }
        }
    }
}
