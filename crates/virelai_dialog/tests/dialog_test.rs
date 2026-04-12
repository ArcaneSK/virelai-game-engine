use virelai_dialog::dialog::{DialogFile, NodeType};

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
    assert_eq!(greeting.text, "Welcome to the tavern, stranger!");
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
