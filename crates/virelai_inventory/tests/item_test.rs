use virelai_inventory::item::{ItemDef, ItemFile, ItemCombination, ItemUseOn};

const SAMPLE_ITEM: &str = r#"
[item]
id = "rusty_key"
name = "Rusty Key"
description = "An old, rusty key. Wonder what it opens?"
icon = "rusty_key.png"

[[combinations]]
with = "oil_can"
result = "oiled_key"
text = "You oil the rusty key. It looks much better now."

[[use_on]]
hotspot = "locked_chest"
text = "You unlock the chest with the key!"
sets = ["chest_opened"]
removes_item = true
"#;

#[test]
fn parse_item_from_toml() {
    let item_file: ItemFile = toml::from_str(SAMPLE_ITEM).expect("Failed to parse TOML");
    assert_eq!(item_file.item.id, "rusty_key");
}

#[test]
fn item_has_name_and_description() {
    let item_file: ItemFile = toml::from_str(SAMPLE_ITEM).unwrap();
    assert_eq!(item_file.item.name, "Rusty Key");
    assert_eq!(item_file.item.description, "An old, rusty key. Wonder what it opens?");
}

#[test]
fn item_has_icon() {
    let item_file: ItemFile = toml::from_str(SAMPLE_ITEM).unwrap();
    assert_eq!(item_file.item.icon, "rusty_key.png");
}

#[test]
fn item_has_combinations() {
    let item_file: ItemFile = toml::from_str(SAMPLE_ITEM).unwrap();
    assert_eq!(item_file.combinations.len(), 1);
    assert_eq!(item_file.combinations[0].with, "oil_can");
    assert_eq!(item_file.combinations[0].result, "oiled_key");
    assert_eq!(item_file.combinations[0].text, "You oil the rusty key. It looks much better now.");
}

#[test]
fn item_has_use_on() {
    let item_file: ItemFile = toml::from_str(SAMPLE_ITEM).unwrap();
    assert_eq!(item_file.use_on.len(), 1);
    assert_eq!(item_file.use_on[0].hotspot, "locked_chest");
    assert_eq!(item_file.use_on[0].text, "You unlock the chest with the key!");
    assert_eq!(item_file.use_on[0].sets, vec!["chest_opened".to_string()]);
    assert!(item_file.use_on[0].removes_item);
}

#[test]
fn item_without_combinations_or_use_on() {
    let toml_str = r#"
[item]
id = "apple"
name = "Apple"
description = "A shiny red apple."
icon = "apple.png"
"#;
    let item_file: ItemFile = toml::from_str(toml_str).expect("Failed to parse TOML");
    assert_eq!(item_file.item.id, "apple");
    assert!(item_file.combinations.is_empty());
    assert!(item_file.use_on.is_empty());
}

#[test]
fn use_on_defaults_removes_item_false() {
    let toml_str = r#"
[item]
id = "lens"
name = "Magnifying Lens"
description = "A small lens."
icon = "lens.png"

[[use_on]]
hotspot = "inscription"
text = "You read the inscription through the lens."
"#;
    let item_file: ItemFile = toml::from_str(toml_str).expect("Failed to parse TOML");
    assert!(!item_file.use_on[0].removes_item);
    assert!(item_file.use_on[0].sets.is_empty());
}
