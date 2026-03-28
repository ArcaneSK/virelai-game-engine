use virelai_input::input_state::*;
use virelai_core::types::Vector2;

#[test]
fn key_not_pressed_by_default() {
    let state = InputState::new();
    assert!(!state.is_key_down(KeyCode::Space));
    assert!(!state.is_key_pressed(KeyCode::Space));
}

#[test]
fn key_down_after_press() {
    let mut state = InputState::new();
    state.set_key_down(KeyCode::Space, true);
    assert!(state.is_key_down(KeyCode::Space));
}

#[test]
fn key_pressed_only_on_first_frame() {
    let mut state = InputState::new();
    state.set_key_down(KeyCode::Space, true);
    assert!(state.is_key_pressed(KeyCode::Space));
    state.end_frame();
    assert!(state.is_key_down(KeyCode::Space));
    assert!(!state.is_key_pressed(KeyCode::Space));
}

#[test]
fn key_released_detection() {
    let mut state = InputState::new();
    state.set_key_down(KeyCode::Space, true);
    state.end_frame();
    state.set_key_down(KeyCode::Space, false);
    assert!(state.is_key_released(KeyCode::Space));
}

#[test]
fn mouse_position_tracking() {
    let mut state = InputState::new();
    state.set_mouse_position(Vector2::new(100.0, 200.0));
    assert_eq!(state.mouse_position(), Vector2::new(100.0, 200.0));
}

#[test]
fn mouse_button_tracking() {
    let mut state = InputState::new();
    state.set_mouse_button(MouseButton::Left, true);
    assert!(state.is_mouse_down(MouseButton::Left));
    assert!(state.is_mouse_pressed(MouseButton::Left));
}
