use virelai_editor::state::*;

#[test]
fn default_editor_state() {
    let state = EditorState::default();
    assert!(state.current_room.is_none());
    assert!(!state.dirty);
    assert_eq!(state.mode, EditMode::Select);
    assert_eq!(state.zoom_level, 1.0);
    assert!(state.show_hotspots);
    assert!(state.show_walkareas);
    assert!(state.show_exits);
    assert!(state.show_walkbehinds);
    assert_eq!(state.active_tab, BottomTab::Console);
    assert_eq!(state.grid_size, 8.0);
}

#[test]
fn mode_switching() {
    let mut state = EditorState::default();
    state.mode = EditMode::PlaceHotspot;
    assert_eq!(state.mode, EditMode::PlaceHotspot);
    state.mode = EditMode::EditWalkArea;
    assert!(state.drawing_polygon.is_empty());
}

#[test]
fn selected_entity_equality() {
    let a = SelectedEntity::Hotspot("lamp".into());
    let b = SelectedEntity::Hotspot("lamp".into());
    let c = SelectedEntity::Exit("door".into());
    assert_eq!(a, b);
    assert_ne!(a, c);
}
