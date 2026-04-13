use virelai_debug::commands::*;

fn test_context() -> ConsoleContext {
    ConsoleContext {
        all_flags: vec![
            ("has_key".to_string(), true),
            ("met_innkeeper".to_string(), false),
        ],
        inventory_items: vec!["rusty_key".to_string(), "lantern".to_string()],
        room_id: "tavern".to_string(),
        hotspot_names: vec![
            ("door".to_string(), "Wooden Door".to_string()),
            ("barrel".to_string(), "Old Barrel".to_string()),
        ],
        player_pos: (640.0, 500.0),
        perf: virelai_debug::perf::PerfStats::new(),
        completion_candidates: vec![],
    }
}

#[test]
fn parse_help_returns_help_text_and_no_action() {
    let ctx = test_context();
    let (output, action) = execute_command("help", &ctx);
    assert!(!output.is_empty());
    assert!(matches!(action, ConsoleAction::None));
}

#[test]
fn parse_flags_lists_all_flags() {
    let ctx = test_context();
    let (output, action) = execute_command("flags", &ctx);
    assert!(output.iter().any(|l| l.contains("has_key")));
    assert!(output.iter().any(|l| l.contains("met_innkeeper")));
    assert!(matches!(action, ConsoleAction::None));
}

#[test]
fn parse_flag_set_returns_set_flag_action() {
    let ctx = test_context();
    let (_, action) = execute_command("flag set has_key true", &ctx);
    assert!(matches!(action, ConsoleAction::SetFlag { ref key, value: true } if key == "has_key"));
}

#[test]
fn parse_flag_get_returns_flag_value() {
    let ctx = test_context();
    let (output, action) = execute_command("flag get has_key", &ctx);
    assert!(output.iter().any(|l| l.contains("true")));
    assert!(matches!(action, ConsoleAction::None));
}

#[test]
fn parse_inventory_lists_items() {
    let ctx = test_context();
    let (output, _) = execute_command("inventory", &ctx);
    assert!(output.iter().any(|l| l.contains("rusty_key")));
    assert!(output.iter().any(|l| l.contains("lantern")));
}

#[test]
fn parse_item_add_returns_add_item_action() {
    let ctx = test_context();
    let (_, action) = execute_command("item add golden_chalice", &ctx);
    assert!(matches!(action, ConsoleAction::AddItem { ref item_id } if item_id == "golden_chalice"));
}

#[test]
fn parse_item_remove_returns_remove_item_action() {
    let ctx = test_context();
    let (_, action) = execute_command("item remove rusty_key", &ctx);
    assert!(matches!(action, ConsoleAction::RemoveItem { ref item_id } if item_id == "rusty_key"));
}

#[test]
fn parse_teleport_returns_teleport_action() {
    let ctx = test_context();
    let (_, action) = execute_command("teleport 100 200", &ctx);
    assert!(matches!(action, ConsoleAction::Teleport { x, y } if (x - 100.0).abs() < 0.01 && (y - 200.0).abs() < 0.01));
}

#[test]
fn parse_room_shows_current_room() {
    let ctx = test_context();
    let (output, _) = execute_command("room", &ctx);
    assert!(output.iter().any(|l| l.contains("tavern")));
}

#[test]
fn parse_room_goto_returns_change_room_action() {
    let ctx = test_context();
    let (_, action) = execute_command("room goto cellar", &ctx);
    assert!(matches!(action, ConsoleAction::ChangeRoom { ref room_id } if room_id == "cellar"));
}

#[test]
fn parse_hotspots_lists_hotspot_names() {
    let ctx = test_context();
    let (output, _) = execute_command("hotspots", &ctx);
    assert!(output.iter().any(|l| l.contains("door") || l.contains("Wooden Door")));
}

#[test]
fn parse_reload_returns_force_reload_action() {
    let ctx = test_context();
    let (_, action) = execute_command("reload", &ctx);
    assert!(matches!(action, ConsoleAction::ForceReload));
}

#[test]
fn parse_save_returns_save_action() {
    let ctx = test_context();
    let (_, action) = execute_command("save 1", &ctx);
    assert!(matches!(action, ConsoleAction::Save { slot: 1 }));
}

#[test]
fn parse_load_returns_load_action() {
    let ctx = test_context();
    let (_, action) = execute_command("load 2", &ctx);
    assert!(matches!(action, ConsoleAction::Load { slot: 2 }));
}

#[test]
fn parse_overlay_returns_toggle_overlay_action() {
    let ctx = test_context();
    let (_, action) = execute_command("overlay hotspots", &ctx);
    assert!(matches!(action, ConsoleAction::ToggleOverlay { ref overlay_type } if overlay_type == "hotspots"));
}

#[test]
fn parse_unknown_command_returns_error() {
    let ctx = test_context();
    let (output, action) = execute_command("foobar", &ctx);
    assert!(output.iter().any(|l| l.contains("Unknown command")));
    assert!(matches!(action, ConsoleAction::None));
}

#[test]
fn parse_flag_set_wrong_args_returns_usage() {
    let ctx = test_context();
    let (output, action) = execute_command("flag set", &ctx);
    assert!(output.iter().any(|l| l.contains("Usage")));
    assert!(matches!(action, ConsoleAction::None));
}

#[test]
fn parse_teleport_wrong_args_returns_usage() {
    let ctx = test_context();
    let (output, action) = execute_command("teleport abc", &ctx);
    assert!(output.iter().any(|l| l.contains("Usage")));
    assert!(matches!(action, ConsoleAction::None));
}

#[test]
fn parse_stats_returns_perf_info() {
    let ctx = test_context();
    let (output, _) = execute_command("stats", &ctx);
    assert!(output.iter().any(|l| l.contains("FPS")));
}

#[test]
fn parse_clear_returns_none_action() {
    let ctx = test_context();
    let (_, action) = execute_command("clear", &ctx);
    // Clear is handled by the console itself, but the command still returns None
    assert!(matches!(action, ConsoleAction::None));
}

#[test]
fn parse_py_eval_returns_py_eval_action() {
    let ctx = test_context();
    let (output, action) = execute_command("py 2 + 2", &ctx);
    assert!(output.iter().any(|l| l.contains("Evaluating")));
    assert!(
        matches!(action, ConsoleAction::PyEval { ref code } if code == "2 + 2")
    );
}

#[test]
fn parse_py_exec_returns_py_exec_action() {
    let ctx = test_context();
    let (output, action) = execute_command("py exec ctx.flags.set('test', True)", &ctx);
    assert!(output.iter().any(|l| l.contains("Executing")));
    assert!(
        matches!(action, ConsoleAction::PyExec { ref code } if code == "ctx.flags.set('test', True)")
    );
}

#[test]
fn parse_py_alone_returns_usage() {
    let ctx = test_context();
    let (output, action) = execute_command("py", &ctx);
    assert!(output.iter().any(|l| l.contains("Usage")));
    assert!(matches!(action, ConsoleAction::None));
}

#[test]
fn parse_py_exec_no_code_returns_usage() {
    let ctx = test_context();
    let (output, action) = execute_command("py exec", &ctx);
    assert!(output.iter().any(|l| l.contains("Usage")));
    assert!(matches!(action, ConsoleAction::None));
}

#[test]
fn help_mentions_py_command() {
    let ctx = test_context();
    let (output, _) = execute_command("help", &ctx);
    assert!(output.iter().any(|l| l.contains("py")));
}

#[test]
fn command_names_includes_py() {
    assert!(COMMAND_NAMES.contains(&"py"));
}
