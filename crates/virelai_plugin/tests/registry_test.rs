use std::fs;
use virelai_plugin::registry::PluginRegistry;

fn create_test_plugins(base: &std::path::Path) {
    // Plugin A: no dependencies
    let a_dir = base.join("plugin_a");
    fs::create_dir_all(&a_dir).unwrap();
    fs::write(a_dir.join("plugin.toml"), r#"
[plugin]
name = "plugin_a"
version = "1.0.0"
engine_version = "0.1.x"
dependencies = []

[provides]
scripts = ["scripts/a.py"]
rooms = ["data/rooms/"]
"#).unwrap();

    // Plugin B: depends on A
    let b_dir = base.join("plugin_b");
    fs::create_dir_all(&b_dir).unwrap();
    fs::write(b_dir.join("plugin.toml"), r#"
[plugin]
name = "plugin_b"
version = "1.0.0"
engine_version = "0.1.x"
dependencies = ["plugin_a"]

[provides]
scripts = ["scripts/b.py"]
"#).unwrap();
}

#[test]
fn load_plugins_in_dependency_order() {
    let base = std::env::temp_dir().join("virelai_registry_test_order");
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();
    create_test_plugins(&base);

    let (registry, errors) = PluginRegistry::load_all(&base, "0.1.0", false);
    assert!(errors.is_empty(), "Errors: {:?}", errors);
    assert_eq!(registry.count(), 2);

    // A should come before B (B depends on A)
    let names: Vec<&str> = registry.list().iter().map(|p| p.manifest.name.as_str()).collect();
    let a_pos = names.iter().position(|n| *n == "plugin_a").unwrap();
    let b_pos = names.iter().position(|n| *n == "plugin_b").unwrap();
    assert!(a_pos < b_pos, "plugin_a should load before plugin_b");

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn detect_circular_dependency() {
    let base = std::env::temp_dir().join("virelai_registry_test_cycle");
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();

    let x_dir = base.join("plugin_x");
    fs::create_dir_all(&x_dir).unwrap();
    fs::write(x_dir.join("plugin.toml"), r#"
[plugin]
name = "plugin_x"
version = "1.0.0"
engine_version = "0.1.x"
dependencies = ["plugin_y"]
"#).unwrap();

    let y_dir = base.join("plugin_y");
    fs::create_dir_all(&y_dir).unwrap();
    fs::write(y_dir.join("plugin.toml"), r#"
[plugin]
name = "plugin_y"
version = "1.0.0"
engine_version = "0.1.x"
dependencies = ["plugin_x"]
"#).unwrap();

    let (registry, errors) = PluginRegistry::load_all(&base, "0.1.0", false);
    // Cycle participants are excluded from the result but non-cycle plugins are kept
    assert_eq!(registry.count(), 0); // both plugins are in the cycle
    assert!(!errors.is_empty());
    assert!(errors.iter().any(|e| e.contains("Circular")), "Expected cycle error, got: {:?}", errors);

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn script_paths_returns_absolute() {
    let base = std::env::temp_dir().join("virelai_registry_test_scripts");
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();
    create_test_plugins(&base);

    let (registry, _) = PluginRegistry::load_all(&base, "0.1.0", false);
    let scripts = registry.script_paths();
    assert_eq!(scripts.len(), 2);
    // All paths should be absolute
    for path in &scripts {
        assert!(path.is_absolute(), "Expected absolute path: {}", path.display());
    }

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn get_by_name() {
    let base = std::env::temp_dir().join("virelai_registry_test_get");
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();
    create_test_plugins(&base);

    let (registry, _) = PluginRegistry::load_all(&base, "0.1.0", false);
    assert!(registry.get("plugin_a").is_some());
    assert!(registry.get("plugin_b").is_some());
    assert!(registry.get("nonexistent").is_none());

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn empty_plugins_dir() {
    let base = std::env::temp_dir().join("virelai_registry_test_empty");
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();

    let (registry, errors) = PluginRegistry::load_all(&base, "0.1.0", false);
    assert_eq!(registry.count(), 0);
    assert!(errors.is_empty());

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn nonexistent_plugins_dir() {
    let base = std::env::temp_dir().join("virelai_registry_test_missing");
    let _ = fs::remove_dir_all(&base);

    let (registry, errors) = PluginRegistry::load_all(&base, "0.1.0", false);
    assert_eq!(registry.count(), 0);
    assert!(errors.is_empty());

    // Don't clean up — it doesn't exist
}
