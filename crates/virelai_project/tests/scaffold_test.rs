//! Integration tests for project scaffolding.

use std::fs;
use virelai_project::scaffold::scaffold_project;

#[test]
fn scaffold_creates_complete_project() {
    let tmp = std::env::temp_dir().join("virelai_scaffold_integ_complete");
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();

    let project_dir = scaffold_project("integ-game", &tmp).unwrap();

    // All subdirectories exist
    assert!(project_dir.join("data/rooms").is_dir());
    assert!(project_dir.join("data/items").is_dir());
    assert!(project_dir.join("dialogs").is_dir());
    assert!(project_dir.join("art").is_dir());
    assert!(project_dir.join("audio").is_dir());
    assert!(project_dir.join("scripts").is_dir());
    assert!(project_dir.join("plugins").is_dir());
    assert!(project_dir.join("locales").is_dir());
    assert!(project_dir.join("saves").is_dir());

    // Starter files exist and are non-empty
    let toml_content = fs::read_to_string(project_dir.join("project.toml")).unwrap();
    assert!(toml_content.contains("name = \"integ-game\""));
    assert!(toml_content.contains("version = \"0.1.0\""));
    assert!(toml_content.contains("start_room = \"start\""));

    let ron_content = fs::read_to_string(project_dir.join("data/rooms/start.ron")).unwrap();
    assert!(ron_content.contains("id: \"start\""));
    assert!(ron_content.contains("walk_areas"));

    let locale_content = fs::read_to_string(project_dir.join("locales/en.toml")).unwrap();
    assert!(locale_content.contains("[ui]"));
    assert!(locale_content.contains("inventory"));
    assert!(locale_content.contains("look"));

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn scaffold_project_toml_parses_as_valid_toml() {
    let tmp = std::env::temp_dir().join("virelai_scaffold_integ_parse");
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();

    scaffold_project("parse-test", &tmp).unwrap();

    let toml_content = fs::read_to_string(tmp.join("parse-test/project.toml")).unwrap();
    let parsed: toml::Value = toml::from_str(&toml_content).expect("project.toml should be valid TOML");

    let project = parsed.get("project").expect("should have [project] section");
    assert_eq!(project.get("name").unwrap().as_str().unwrap(), "parse-test");
    assert_eq!(project.get("start_room").unwrap().as_str().unwrap(), "start");

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn scaffold_start_ron_parses_as_valid_ron() {
    let tmp = std::env::temp_dir().join("virelai_scaffold_integ_ron");
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();

    scaffold_project("ron-test", &tmp).unwrap();

    let ron_content = fs::read_to_string(tmp.join("ron-test/data/rooms/start.ron")).unwrap();
    // Verify it parses as valid RON
    let parsed: ron::Value = ron::from_str(&ron_content).expect("start.ron should be valid RON");
    // It should be a map/struct with an "id" field
    assert!(ron_content.contains("id: \"start\""));
    drop(parsed);

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn scaffold_rejects_invalid_names() {
    let tmp = std::env::temp_dir().join("virelai_scaffold_integ_invalid");
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();

    // Special characters
    assert!(scaffold_project("bad:name", &tmp).is_err());
    assert!(scaffold_project("bad*name", &tmp).is_err());
    assert!(scaffold_project("bad?name", &tmp).is_err());
    assert!(scaffold_project("bad<name", &tmp).is_err());
    assert!(scaffold_project("bad>name", &tmp).is_err());
    assert!(scaffold_project("bad|name", &tmp).is_err());
    assert!(scaffold_project("bad\"name", &tmp).is_err());
    assert!(scaffold_project("bad/name", &tmp).is_err());
    assert!(scaffold_project("bad\\name", &tmp).is_err());

    // Empty / whitespace
    assert!(scaffold_project("", &tmp).is_err());
    assert!(scaffold_project("   ", &tmp).is_err());

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn scaffold_errors_on_existing_directory() {
    let tmp = std::env::temp_dir().join("virelai_scaffold_integ_exists");
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(tmp.join("existing")).unwrap();

    let result = scaffold_project("existing", &tmp);
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("already exists"));

    let _ = fs::remove_dir_all(&tmp);
}
