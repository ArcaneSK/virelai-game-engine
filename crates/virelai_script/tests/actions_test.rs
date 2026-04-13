use virelai_script::actions::{ScriptAction, ScriptDrawCommand};

#[test]
fn construct_set_flag_action() {
    let action = ScriptAction::SetFlag { key: "has_key".into(), value: true };
    if let ScriptAction::SetFlag { key, value } = &action {
        assert_eq!(key, "has_key");
        assert_eq!(*value, true);
    } else {
        panic!("Expected SetFlag");
    }
}

#[test]
fn construct_all_action_variants() {
    // Verify every variant can be constructed without panic
    let actions: Vec<ScriptAction> = vec![
        ScriptAction::SetFlag { key: "k".into(), value: true },
        ScriptAction::AddItem { item_id: "sword".into() },
        ScriptAction::RemoveItem { item_id: "sword".into() },
        ScriptAction::StartDialog { character_id: "npc".into(), start_node: "greeting".into() },
        ScriptAction::GoToRoom { room_id: "hall".into() },
        ScriptAction::SetPlayerPosition { x: 100.0, y: 200.0 },
        ScriptAction::WalkPlayerTo { x: 300.0, y: 400.0 },
        ScriptAction::SetCameraPosition { x: 0.0, y: 0.0 },
        ScriptAction::SetCameraFollowSpeed { speed: 5.0 },
        ScriptAction::PlayMusic { path: "audio/theme.ogg".into() },
        ScriptAction::StopMusic,
        ScriptAction::SetAnimationState { state_name: "walk_right".into() },
        ScriptAction::DrawText {
            text: "Hello".into(), x: 10.0, y: 20.0, scale: 1.0, color: (255, 255, 255, 255),
        },
        ScriptAction::DrawRect { x: 0.0, y: 0.0, w: 100.0, h: 50.0, color: (0, 0, 0, 128) },
        ScriptAction::ClearDrawing,
        ScriptAction::Log { message: "test".into() },
    ];
    assert_eq!(actions.len(), 16);
}

#[test]
fn script_draw_command_variants() {
    let cmds: Vec<ScriptDrawCommand> = vec![
        ScriptDrawCommand::Text {
            text: "hello".into(), x: 10.0, y: 20.0, scale: 1.0, color: (255, 255, 255, 255),
        },
        ScriptDrawCommand::Rect {
            x: 0.0, y: 0.0, w: 50.0, h: 50.0, color: (128, 128, 128, 200),
        },
    ];
    assert_eq!(cmds.len(), 2);
}
