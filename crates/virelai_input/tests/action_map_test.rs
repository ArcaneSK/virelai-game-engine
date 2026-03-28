use virelai_input::action_map::*;
use virelai_input::input_state::*;

#[test]
fn action_maps_to_key() {
    let mut map = ActionMap::new();
    map.bind("interact", InputBinding::Key(KeyCode::Space));
    let mut input = InputState::new();
    input.set_key_down(KeyCode::Space, true);
    assert!(map.is_action_pressed("interact", &input));
}

#[test]
fn action_maps_to_mouse_button() {
    let mut map = ActionMap::new();
    map.bind("interact", InputBinding::Mouse(MouseButton::Left));
    let mut input = InputState::new();
    input.set_mouse_button(MouseButton::Left, true);
    assert!(map.is_action_pressed("interact", &input));
}

#[test]
fn unbound_action_is_never_pressed() {
    let map = ActionMap::new();
    let input = InputState::new();
    assert!(!map.is_action_pressed("nonexistent", &input));
}

#[test]
fn multiple_bindings_for_same_action() {
    let mut map = ActionMap::new();
    map.bind("interact", InputBinding::Key(KeyCode::Space));
    map.bind("interact", InputBinding::Mouse(MouseButton::Left));
    let mut input = InputState::new();
    input.set_mouse_button(MouseButton::Left, true);
    assert!(map.is_action_pressed("interact", &input));
}
