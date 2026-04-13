use virelai_dialog::dialog::{DialogFile, NodeType};
use virelai_dialog::engine::DialogEngine;
use virelai_core::FlagStore;

const SAMPLE_DIALOG: &str = r#"
[meta]
character_id = "innkeeper"
portrait = "innkeeper_portrait.png"

[[nodes]]
id = "greeting"
type = "say"
text = "Welcome to the tavern, stranger!"
next = "greeting_choices"
sets = []

[[nodes]]
id = "greeting_choices"
type = "choice"
text = "What'll it be?"
choices = [
    { text = "Tell me about the ship", next = "ship_talk" },
    { text = "I need a room", next = "room_talk", requires = ["has_coin"] },
    { text = "Goodbye", next = "goodbye" },
]

[[nodes]]
id = "ship_talk"
type = "say"
text = "Aye, a fine vessel she was..."
next = "greeting_choices"
sets = ["talked_about_ship"]

[[nodes]]
id = "goodbye"
type = "say"
text = "Safe travels!"
"#;

#[test]
fn parse_dialog_from_toml() {
    let dialog: DialogFile = toml::from_str(SAMPLE_DIALOG).expect("Failed to parse TOML");
    assert_eq!(dialog.meta.character_id, "innkeeper");
}

#[test]
fn dialog_has_portrait() {
    let dialog: DialogFile = toml::from_str(SAMPLE_DIALOG).unwrap();
    assert_eq!(dialog.meta.portrait.as_deref(), Some("innkeeper_portrait.png"));
}

#[test]
fn dialog_has_nodes() {
    let dialog: DialogFile = toml::from_str(SAMPLE_DIALOG).unwrap();
    assert_eq!(dialog.nodes.len(), 4);
}

#[test]
fn say_node_has_correct_type() {
    let dialog: DialogFile = toml::from_str(SAMPLE_DIALOG).unwrap();
    let greeting = &dialog.nodes[0];
    assert_eq!(greeting.id, "greeting");
    assert_eq!(greeting.node_type, NodeType::Say);
    assert_eq!(greeting.text.as_deref(), Some("Welcome to the tavern, stranger!"));
    assert_eq!(greeting.next.as_deref(), Some("greeting_choices"));
}

#[test]
fn choice_node_has_choices() {
    let dialog: DialogFile = toml::from_str(SAMPLE_DIALOG).unwrap();
    let choices_node = &dialog.nodes[1];
    assert_eq!(choices_node.node_type, NodeType::Choice);
    assert_eq!(choices_node.choices.len(), 3);
    assert_eq!(choices_node.choices[0].text, "Tell me about the ship");
    assert_eq!(choices_node.choices[0].next, "ship_talk");
}

#[test]
fn choice_with_requires() {
    let dialog: DialogFile = toml::from_str(SAMPLE_DIALOG).unwrap();
    let choices_node = &dialog.nodes[1];
    let room_choice = &choices_node.choices[1];
    assert_eq!(room_choice.requires, vec!["has_coin".to_string()]);
}

#[test]
fn choice_without_requires_defaults_empty() {
    let dialog: DialogFile = toml::from_str(SAMPLE_DIALOG).unwrap();
    let choices_node = &dialog.nodes[1];
    let ship_choice = &choices_node.choices[0];
    assert!(ship_choice.requires.is_empty());
}

#[test]
fn say_node_with_sets() {
    let dialog: DialogFile = toml::from_str(SAMPLE_DIALOG).unwrap();
    let ship_talk = &dialog.nodes[2];
    assert_eq!(ship_talk.sets, vec!["talked_about_ship".to_string()]);
}

#[test]
fn say_node_without_next_ends_dialog() {
    let dialog: DialogFile = toml::from_str(SAMPLE_DIALOG).unwrap();
    let goodbye = &dialog.nodes[3];
    assert_eq!(goodbye.id, "goodbye");
    assert!(goodbye.next.is_none());
}

#[test]
fn dialog_without_portrait() {
    let toml_str = r#"
[meta]
character_id = "guard"

[[nodes]]
id = "hello"
type = "say"
text = "Move along."
"#;
    let dialog: DialogFile = toml::from_str(toml_str).expect("Failed to parse TOML");
    assert_eq!(dialog.meta.character_id, "guard");
    assert!(dialog.meta.portrait.is_none());
}

const ENGINE_DIALOG: &str = r#"
[meta]
character_id = "innkeeper"

[[nodes]]
id = "greeting"
type = "say"
text = "Welcome to the tavern!"
next = "greeting_choices"

[[nodes]]
id = "greeting_choices"
type = "choice"
text = "What'll it be?"
choices = [
    { text = "Tell me about the ship", next = "ship_talk" },
    { text = "I need a room", next = "room_talk", requires = ["has_coin"] },
    { text = "Goodbye", next = "goodbye" },
]

[[nodes]]
id = "ship_talk"
type = "say"
text = "Aye, a fine vessel she was..."
next = "greeting_choices"
sets = ["talked_about_ship"]

[[nodes]]
id = "room_talk"
type = "say"
text = "That'll be one coin."
next = "goodbye"

[[nodes]]
id = "goodbye"
type = "say"
text = "Safe travels!"
"#;

#[test]
fn engine_load_and_start_dialog() {
    let mut engine = DialogEngine::new();
    engine.load_from_toml(ENGINE_DIALOG).unwrap();
    let state = engine.start_dialog("innkeeper", "greeting");
    assert!(state.is_some());
    let state = state.unwrap();
    assert_eq!(state.character_id, "innkeeper");
    assert_eq!(state.current_node_id, "greeting");
    assert!(!state.finished);
}

#[test]
fn engine_start_nonexistent_character() {
    let engine = DialogEngine::new();
    let state = engine.start_dialog("nobody", "greeting");
    assert!(state.is_none());
}

#[test]
fn engine_get_node() {
    let mut engine = DialogEngine::new();
    engine.load_from_toml(ENGINE_DIALOG).unwrap();
    let node = engine.get_node("innkeeper", "greeting");
    assert!(node.is_some());
    assert_eq!(node.unwrap().text.as_deref(), Some("Welcome to the tavern!"));
}

#[test]
fn advance_say_node_goes_to_next() {
    let mut engine = DialogEngine::new();
    engine.load_from_toml(ENGINE_DIALOG).unwrap();
    let mut state = engine.start_dialog("innkeeper", "greeting").unwrap();
    state.advance(0, &engine);
    assert_eq!(state.current_node_id, "greeting_choices");
    assert!(!state.finished);
}

#[test]
fn advance_choice_node_uses_choice_index() {
    let mut engine = DialogEngine::new();
    engine.load_from_toml(ENGINE_DIALOG).unwrap();
    let mut state = engine.start_dialog("innkeeper", "greeting").unwrap();
    state.advance(0, &engine); // greeting -> greeting_choices
    state.advance(0, &engine); // Select "Tell me about the ship"
    assert_eq!(state.current_node_id, "ship_talk");
}

#[test]
fn advance_to_end_sets_finished() {
    let mut engine = DialogEngine::new();
    engine.load_from_toml(ENGINE_DIALOG).unwrap();
    let mut state = engine.start_dialog("innkeeper", "greeting").unwrap();
    state.advance(0, &engine); // greeting -> greeting_choices
    state.advance(2, &engine); // "Goodbye" -> goodbye
    assert_eq!(state.current_node_id, "goodbye");
    assert!(!state.finished);
    state.advance(0, &engine); // goodbye (no next) -> finished
    assert!(state.finished);
}

#[test]
fn available_choices_filters_by_flags() {
    let mut engine = DialogEngine::new();
    engine.load_from_toml(ENGINE_DIALOG).unwrap();
    let node = engine.get_node("innkeeper", "greeting_choices").unwrap();

    let flags = FlagStore::new();
    let choices = engine.available_choices(node, &flags);
    assert_eq!(choices.len(), 2);
    assert_eq!(choices[0].0, 0);
    assert_eq!(choices[1].0, 2);

    let mut flags = FlagStore::new();
    flags.set("has_coin", true);
    let choices = engine.available_choices(node, &flags);
    assert_eq!(choices.len(), 3);
}

#[test]
fn get_sets_from_node() {
    let mut engine = DialogEngine::new();
    engine.load_from_toml(ENGINE_DIALOG).unwrap();
    let node = engine.get_node("innkeeper", "ship_talk").unwrap();
    assert_eq!(node.sets, vec!["talked_about_ship".to_string()]);
}

#[test]
fn parse_ai_profile() {
    let toml = r#"
[meta]
character_id = "innkeeper"

[ai_profile]
personality = "Grizzled innkeeper"
speech_style = "Direct and plain"
knowledge = ["local legends", "ship routes"]
secrets = ["knows where treasure is"]

[[nodes]]
id = "greeting"
type = "say"
text = "Hello!"
"#;
    let file = DialogFile::from_toml(toml).unwrap();
    let profile = file.ai_profile.unwrap();
    assert_eq!(profile.personality, "Grizzled innkeeper");
    assert_eq!(profile.speech_style, "Direct and plain");
    assert_eq!(profile.knowledge, vec!["local legends", "ship routes"]);
    assert_eq!(profile.secrets, vec!["knows where treasure is"]);
}

#[test]
fn parse_without_ai_profile_backward_compat() {
    let toml = r#"
[meta]
character_id = "npc"

[[nodes]]
id = "greeting"
type = "say"
text = "Hello!"
"#;
    let file = DialogFile::from_toml(toml).unwrap();
    assert!(file.ai_profile.is_none());
}

#[test]
fn parse_ai_node_type() {
    let toml = r#"
[meta]
character_id = "innkeeper"

[[nodes]]
id = "ai_response"
type = "ai"
fallback = "The seas are rough."
constraints = "Keep under 100 words."
enabled = true
next = "greeting"

[[nodes]]
id = "greeting"
type = "say"
text = "Hello!"
"#;
    let file = DialogFile::from_toml(toml).unwrap();
    let ai_node = file.find_node("ai_response").unwrap();
    assert_eq!(ai_node.node_type, NodeType::Ai);
    assert!(ai_node.text.is_none());
    assert_eq!(ai_node.fallback.as_deref(), Some("The seas are rough."));
    assert_eq!(ai_node.constraints.as_deref(), Some("Keep under 100 words."));
    assert!(ai_node.enabled);
}

#[test]
fn ai_node_defaults() {
    let toml = r#"
[meta]
character_id = "innkeeper"

[[nodes]]
id = "ai_response"
type = "ai"
next = "end"

[[nodes]]
id = "end"
type = "say"
text = "Goodbye."
"#;
    let file = DialogFile::from_toml(toml).unwrap();
    let ai_node = file.find_node("ai_response").unwrap();
    assert_eq!(ai_node.node_type, NodeType::Ai);
    assert!(ai_node.text.is_none());
    assert!(ai_node.fallback.is_none());
    assert!(ai_node.constraints.is_none());
    assert!(ai_node.enabled); // default true
}

#[test]
fn advance_through_ai_node() {
    // Create a dialog with: say -> ai -> say
    let toml_str = r#"
[meta]
character_id = "test_npc"

[[nodes]]
id = "start"
type = "say"
text = "Hello"
next = "ai_node"

[[nodes]]
id = "ai_node"
type = "ai"
fallback = "Fallback text"
next = "end"

[[nodes]]
id = "end"
type = "say"
text = "Goodbye"
"#;
    let mut engine = DialogEngine::new();
    engine.load_from_toml(toml_str).unwrap();
    let mut state = engine.start_dialog("test_npc", "start").unwrap();

    state.advance(0, &engine); // start -> ai_node
    assert_eq!(state.current_node_id, "ai_node");

    state.advance(0, &engine); // ai_node -> end
    assert_eq!(state.current_node_id, "end");

    state.advance(0, &engine); // end -> finished
    assert!(state.finished);
}

#[test]
fn parse_dialog_node_with_text_key() {
    let toml_str = r#"
[meta]
character_id = "innkeeper"

[[nodes]]
id = "greeting"
type = "say"
text = "Welcome!"
text_key = "dialog.innkeeper.greeting"
next = "farewell"

[[nodes]]
id = "farewell"
type = "say"
text = "Goodbye."
"#;
    let dialog = DialogFile::from_toml(toml_str).unwrap();
    assert_eq!(dialog.nodes[0].text_key, Some("dialog.innkeeper.greeting".to_string()));
    assert_eq!(dialog.nodes[1].text_key, None);
}

#[test]
fn parse_dialog_choice_with_text_key() {
    let toml_str = r#"
[meta]
character_id = "innkeeper"

[[nodes]]
id = "ask"
type = "choice"
text = "What would you like?"

[[nodes.choices]]
text = "A room"
text_key = "dialog.innkeeper.choice_room"
next = "room"

[[nodes.choices]]
text = "A drink"
next = "drink"
"#;
    let dialog = DialogFile::from_toml(toml_str).unwrap();
    let choices = &dialog.nodes[0].choices;
    assert_eq!(choices[0].text_key, Some("dialog.innkeeper.choice_room".to_string()));
    assert_eq!(choices[1].text_key, None);
}

#[test]
fn dialog_from_toml_bytes_round_trip() {
    let bytes = SAMPLE_DIALOG.as_bytes();
    let dialog = DialogFile::from_toml_bytes(bytes).expect("Failed to parse TOML bytes");
    assert_eq!(dialog.meta.character_id, "innkeeper");
    assert_eq!(dialog.nodes.len(), 4);
}

#[test]
fn dialog_from_toml_bytes_invalid_utf8() {
    let bad_bytes: &[u8] = &[0xFF, 0xFE, 0x00];
    let result = DialogFile::from_toml_bytes(bad_bytes);
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("UTF-8"));
}
