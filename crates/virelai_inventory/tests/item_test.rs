use virelai_inventory::item::{ItemDef, ItemFile, ItemCombination, ItemUseOn};
use virelai_inventory::registry::ItemRegistry;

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

const KEY_TOML: &str = r#"
[item]
id = "rusty_key"
name = "Rusty Key"
description = "An old, rusty key."
icon = "rusty_key.png"

[[combinations]]
with = "oil_can"
result = "oiled_key"
text = "You oil the rusty key."

[[use_on]]
hotspot = "locked_chest"
text = "You unlock the chest!"
sets = ["chest_opened"]
removes_item = true
"#;

const OIL_TOML: &str = r#"
[item]
id = "oil_can"
name = "Oil Can"
description = "A small can of oil."
icon = "oil_can.png"
"#;

#[test]
fn registry_load_and_get() {
    let mut registry = ItemRegistry::new();
    registry.load_from_toml(KEY_TOML).unwrap();
    let item = registry.get("rusty_key");
    assert!(item.is_some());
    assert_eq!(item.unwrap().name, "Rusty Key");
}

#[test]
fn registry_get_missing_returns_none() {
    let registry = ItemRegistry::new();
    assert!(registry.get("nonexistent").is_none());
}

#[test]
fn registry_find_combination_forward() {
    let mut registry = ItemRegistry::new();
    registry.load_from_toml(KEY_TOML).unwrap();
    registry.load_from_toml(OIL_TOML).unwrap();
    // rusty_key + oil_can
    let combo = registry.find_combination("rusty_key", "oil_can");
    assert!(combo.is_some());
    assert_eq!(combo.unwrap().result, "oiled_key");
}

#[test]
fn registry_find_combination_reverse() {
    let mut registry = ItemRegistry::new();
    registry.load_from_toml(KEY_TOML).unwrap();
    registry.load_from_toml(OIL_TOML).unwrap();
    // oil_can + rusty_key (reversed order)
    let combo = registry.find_combination("oil_can", "rusty_key");
    assert!(combo.is_some());
    assert_eq!(combo.unwrap().result, "oiled_key");
}

#[test]
fn registry_find_combination_no_match() {
    let mut registry = ItemRegistry::new();
    registry.load_from_toml(KEY_TOML).unwrap();
    let combo = registry.find_combination("rusty_key", "apple");
    assert!(combo.is_none());
}

#[test]
fn registry_find_use_on() {
    let mut registry = ItemRegistry::new();
    registry.load_from_toml(KEY_TOML).unwrap();
    let use_on = registry.find_use_on("rusty_key", "locked_chest");
    assert!(use_on.is_some());
    assert_eq!(use_on.unwrap().text, "You unlock the chest!");
    assert!(use_on.unwrap().removes_item);
}

#[test]
fn registry_find_use_on_no_match() {
    let mut registry = ItemRegistry::new();
    registry.load_from_toml(KEY_TOML).unwrap();
    let use_on = registry.find_use_on("rusty_key", "door");
    assert!(use_on.is_none());
}

#[test]
fn item_from_toml_bytes_round_trip() {
    let bytes = SAMPLE_ITEM.as_bytes();
    let item_file = ItemFile::from_toml_bytes(bytes).expect("Failed to parse TOML bytes");
    assert_eq!(item_file.item.id, "rusty_key");
    assert_eq!(item_file.item.name, "Rusty Key");
    assert_eq!(item_file.combinations.len(), 1);
    assert_eq!(item_file.use_on.len(), 1);
}

#[test]
fn item_from_toml_bytes_invalid_utf8() {
    let bad_bytes: &[u8] = &[0xFF, 0xFE, 0x00];
    let result = ItemFile::from_toml_bytes(bad_bytes);
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("UTF-8"));
}
