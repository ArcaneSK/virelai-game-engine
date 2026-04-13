//! Project scaffolding -- creates new game project directory structures.

use std::fs;
use std::path::{Path, PathBuf};

/// Characters forbidden in project names (invalid as directory names).
const INVALID_CHARS: &[char] = &['/', '\\', ':', '*', '?', '"', '<', '>', '|'];

/// Starter project.toml template. `{name}` is replaced with the project name.
const PROJECT_TOML_TEMPLATE: &str = r#"[project]
name = "{name}"
version = "0.1.0"
start_room = "start"

[display]
width = 1280
height = 720

[localization]
default_locale = "en"
supported_locales = ["en"]
"#;

/// Starter room definition (RON format).
const START_RON: &str = r#"(
    id: "start",
    background_color: (0.15, 0.15, 0.2, 1.0),
    layers: [],
    walk_areas: [
        (id: "main", polygon: [(100.0, 400.0), (1180.0, 400.0), (1180.0, 680.0), (100.0, 680.0)]),
    ],
    walkbehinds: [],
    hotspots: [],
    exits: [],
    music: None,
)
"#;

/// Starter English locale strings.
const EN_TOML: &str = r#"[ui]
inventory = "Inventory"
look = "Look"
take = "Take"
use_verb = "Use"
talk = "Talk"
"#;

/// Validate a project name for use as a directory name.
fn validate_name(name: &str) -> Result<(), String> {
    if name.is_empty() || name.trim().is_empty() {
        return Err("Project name cannot be empty or whitespace-only".to_string());
    }
    for ch in INVALID_CHARS {
        if name.contains(*ch) {
            return Err(format!(
                "Project name contains invalid character '{ch}'"
            ));
        }
    }
    Ok(())
}

/// Scaffold a new game project at `parent_dir/<name>/`.
///
/// Creates the full directory tree, writes starter project.toml, start.ron,
/// and en.toml. Returns the path to the new project directory.
pub fn scaffold_project(name: &str, parent_dir: &Path) -> Result<PathBuf, String> {
    validate_name(name)?;

    let project_dir = parent_dir.join(name);
    if project_dir.exists() {
        return Err(format!(
            "Directory '{}' already exists",
            project_dir.display()
        ));
    }

    // Create all subdirectories
    let subdirs = [
        "data/rooms",
        "data/items",
        "dialogs",
        "art",
        "audio",
        "scripts",
        "plugins",
        "locales",
        "saves",
    ];
    for subdir in &subdirs {
        fs::create_dir_all(project_dir.join(subdir))
            .map_err(|e| format!("Failed to create directory {subdir}: {e}"))?;
    }

    // Write project.toml
    let project_toml = PROJECT_TOML_TEMPLATE.replace("{name}", name);
    fs::write(project_dir.join("project.toml"), project_toml)
        .map_err(|e| format!("Failed to write project.toml: {e}"))?;

    // Write start.ron
    fs::write(project_dir.join("data/rooms/start.ron"), START_RON)
        .map_err(|e| format!("Failed to write start.ron: {e}"))?;

    // Write en.toml
    fs::write(project_dir.join("locales/en.toml"), EN_TOML)
        .map_err(|e| format!("Failed to write en.toml: {e}"))?;

    Ok(project_dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scaffold_creates_directory_structure() {
        let tmp = std::env::temp_dir().join("virelai_scaffold_test_dirs");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        let result = scaffold_project("test-game", &tmp);
        assert!(result.is_ok());
        let project_dir = result.unwrap();

        // Verify all directories exist
        assert!(project_dir.join("data/rooms").is_dir());
        assert!(project_dir.join("data/items").is_dir());
        assert!(project_dir.join("dialogs").is_dir());
        assert!(project_dir.join("art").is_dir());
        assert!(project_dir.join("audio").is_dir());
        assert!(project_dir.join("scripts").is_dir());
        assert!(project_dir.join("plugins").is_dir());
        assert!(project_dir.join("locales").is_dir());
        assert!(project_dir.join("saves").is_dir());

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn scaffold_writes_project_toml() {
        let tmp = std::env::temp_dir().join("virelai_scaffold_test_toml");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        scaffold_project("my-adventure", &tmp).unwrap();

        let toml_path = tmp.join("my-adventure/project.toml");
        assert!(toml_path.is_file());
        let contents = fs::read_to_string(&toml_path).unwrap();
        assert!(contents.contains("name = \"my-adventure\""));
        assert!(contents.contains("start_room = \"start\""));

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn scaffold_writes_start_room() {
        let tmp = std::env::temp_dir().join("virelai_scaffold_test_room");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        scaffold_project("room-test", &tmp).unwrap();

        let ron_path = tmp.join("room-test/data/rooms/start.ron");
        assert!(ron_path.is_file());
        let contents = fs::read_to_string(&ron_path).unwrap();
        assert!(contents.contains("id: \"start\""));

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn scaffold_writes_locale_file() {
        let tmp = std::env::temp_dir().join("virelai_scaffold_test_locale");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        scaffold_project("locale-test", &tmp).unwrap();

        let locale_path = tmp.join("locale-test/locales/en.toml");
        assert!(locale_path.is_file());
        let contents = fs::read_to_string(&locale_path).unwrap();
        assert!(contents.contains("[ui]"));
        assert!(contents.contains("inventory"));

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn scaffold_rejects_invalid_name_with_special_chars() {
        let tmp = std::env::temp_dir().join("virelai_scaffold_test_invalid");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        let result = scaffold_project("my:game", &tmp);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("invalid character"));

        let result = scaffold_project("my/game", &tmp);
        assert!(result.is_err());

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn scaffold_rejects_empty_name() {
        let tmp = std::env::temp_dir().join("virelai_scaffold_test_empty");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        let result = scaffold_project("", &tmp);
        assert!(result.is_err());

        let result = scaffold_project("   ", &tmp);
        assert!(result.is_err());

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn scaffold_errors_on_existing_directory() {
        let tmp = std::env::temp_dir().join("virelai_scaffold_test_exists");
        let _ = fs::remove_dir_all(&tmp);
        let project_dir = tmp.join("existing-game");
        fs::create_dir_all(&project_dir).unwrap();

        let result = scaffold_project("existing-game", &tmp);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("already exists"));

        let _ = fs::remove_dir_all(&tmp);
    }
}
