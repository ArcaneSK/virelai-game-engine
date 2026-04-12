use std::collections::HashSet;
use virelai_asset::validation::*;

#[test]
fn detect_missing_room_refs() {
    // Room "tavern" has an exit to "castle", but "castle" is not a known room
    let known_rooms: HashSet<String> = ["tavern", "street"].iter().map(|s| s.to_string()).collect();
    let exit_targets: Vec<(String, String)> = vec![
        ("tavern".into(), "street".into()),   // valid
        ("tavern".into(), "castle".into()),   // missing!
    ];
    let errors = validate(
        &known_rooms,
        &HashSet::new(),
        &HashSet::new(),
        &exit_targets,
        &[],
        &[],
        &[],
        &HashSet::new(),
        &[],
    );
    assert!(errors.iter().any(|e| e.severity == Severity::Error && e.message.contains("castle")));
}

#[test]
fn detect_missing_dialog_refs() {
    let known_dialogs: HashSet<String> = ["innkeeper"].iter().map(|s| s.to_string()).collect();
    let dialog_refs: Vec<(String, String)> = vec![
        ("tavern".into(), "innkeeper".into()),  // valid
        ("tavern".into(), "merchant".into()),   // missing!
    ];
    let errors = validate(
        &HashSet::new(),
        &known_dialogs,
        &HashSet::new(),
        &[],
        &dialog_refs,
        &[],
        &[],
        &HashSet::new(),
        &[],
    );
    assert!(errors.iter().any(|e| e.severity == Severity::Error && e.message.contains("merchant")));
}

#[test]
fn detect_missing_item_refs() {
    let known_items: HashSet<String> = ["rusty_key"].iter().map(|s| s.to_string()).collect();
    let pickup_refs: Vec<(String, String)> = vec![
        ("tavern".into(), "rusty_key".into()),   // valid
        ("street".into(), "gold_coin".into()),   // missing!
    ];
    let errors = validate(
        &HashSet::new(),
        &HashSet::new(),
        &known_items,
        &[],
        &[],
        &pickup_refs,
        &[],
        &HashSet::new(),
        &[],
    );
    assert!(errors.iter().any(|e| e.severity == Severity::Error && e.message.contains("gold_coin")));
}

#[test]
fn clean_project_has_no_errors() {
    let known_rooms: HashSet<String> = ["tavern", "street"].iter().map(|s| s.to_string()).collect();
    let known_dialogs: HashSet<String> = ["innkeeper"].iter().map(|s| s.to_string()).collect();
    let known_items: HashSet<String> = ["rusty_key"].iter().map(|s| s.to_string()).collect();
    let exit_targets = vec![("tavern".into(), "street".into())];
    let dialog_refs = vec![("tavern".into(), "innkeeper".into())];
    let pickup_refs = vec![("tavern".into(), "rusty_key".into())];
    let errors = validate(
        &known_rooms,
        &known_dialogs,
        &known_items,
        &exit_targets,
        &dialog_refs,
        &pickup_refs,
        &[],
        &HashSet::new(),
        &[],
    );
    let real_errors: Vec<_> = errors.iter().filter(|e| e.severity == Severity::Error).collect();
    assert!(real_errors.is_empty(), "Expected no errors, got: {:?}", real_errors);
}

#[test]
fn detect_missing_use_on_hotspot() {
    let known_items: HashSet<String> = ["oil_can"].iter().map(|s| s.to_string()).collect();
    let known_hotspots: HashSet<String> = ["door_hinge"].iter().map(|s| s.to_string()).collect();
    let use_on_refs = vec![
        ("oil_can".into(), "door_hinge".into()),    // valid
        ("oil_can".into(), "broken_lock".into()),   // missing!
    ];
    let errors = validate(
        &HashSet::new(),
        &HashSet::new(),
        &known_items,
        &[],
        &[],
        &[],
        &use_on_refs,
        &known_hotspots,
        &[],
    );
    assert!(errors.iter().any(|e| e.severity == Severity::Error && e.message.contains("broken_lock")));
}

#[test]
fn detect_missing_asset_file() {
    let missing_path = std::path::PathBuf::from("/nonexistent/path/texture.png");
    let asset_files = vec![
        ("art/texture.png".to_string(), missing_path),
    ];
    let errors = validate(
        &HashSet::new(),
        &HashSet::new(),
        &HashSet::new(),
        &[],
        &[],
        &[],
        &[],
        &HashSet::new(),
        &asset_files,
    );
    assert!(errors.iter().any(|e| e.severity == Severity::Error && e.message.contains("art/texture.png")));
}
