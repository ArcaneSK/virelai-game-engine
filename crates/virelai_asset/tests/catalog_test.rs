use std::fs;
use std::path::{Path, PathBuf};
use virelai_asset::catalog::*;

fn setup_test_project(suffix: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("virelai_catalog_test_{}", suffix));
    let _ = fs::remove_dir_all(&root);

    let rooms_dir = root.join("data/rooms");
    let dialogs_dir = root.join("dialogs");
    let items_dir = root.join("data/items");
    let art_dir = root.join("art");
    let audio_dir = root.join("audio");

    fs::create_dir_all(&rooms_dir).unwrap();
    fs::create_dir_all(&dialogs_dir).unwrap();
    fs::create_dir_all(&items_dir).unwrap();
    fs::create_dir_all(&art_dir).unwrap();
    fs::create_dir_all(&audio_dir).unwrap();

    fs::write(rooms_dir.join("tavern.ron"), "()").unwrap();
    fs::write(rooms_dir.join("street.ron"), "()").unwrap();
    fs::write(dialogs_dir.join("innkeeper.toml"), "").unwrap();
    fs::write(items_dir.join("rusty_key.toml"), "").unwrap();
    fs::write(items_dir.join("oil_can.toml"), "").unwrap();
    fs::write(art_dir.join("bg.png"), &[0u8; 4]).unwrap();
    fs::write(audio_dir.join("music.ogg"), &[0u8; 4]).unwrap();

    root
}

fn make_scan_dirs(root: &Path) -> ScanDirs {
    ScanDirs {
        project_root: root.to_path_buf(),
        rooms: root.join("data/rooms"),
        dialogs: root.join("dialogs"),
        items: root.join("data/items"),
        art: root.join("art"),
        audio: root.join("audio"),
        scripts: root.join("scripts"),
        plugins: root.join("plugins"),
        locales: root.join("locales"),
    }
}

#[test]
fn scan_finds_all_types() {
    let root = setup_test_project("scan");
    let dirs = make_scan_dirs(&root);
    let catalog = AssetCatalog::scan(&dirs);
    assert_eq!(catalog.count(), 7);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn list_by_type() {
    let root = setup_test_project("list");
    let dirs = make_scan_dirs(&root);
    let catalog = AssetCatalog::scan(&dirs);
    assert_eq!(catalog.list(AssetType::Room).len(), 2);
    assert_eq!(catalog.list(AssetType::Dialog).len(), 1);
    assert_eq!(catalog.list(AssetType::Item).len(), 2);
    assert_eq!(catalog.list(AssetType::Texture).len(), 1);
    assert_eq!(catalog.list(AssetType::Audio).len(), 1);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn find_by_relative_path() {
    let root = setup_test_project("find");
    let dirs = make_scan_dirs(&root);
    let catalog = AssetCatalog::scan(&dirs);
    let entry = catalog.find("data/rooms/tavern.ron");
    assert!(entry.is_some());
    assert_eq!(entry.unwrap().asset_type, AssetType::Room);
    assert!(catalog.find("nonexistent.ron").is_none());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn rescan_picks_up_new_files() {
    let root = setup_test_project("rescan");
    let dirs = make_scan_dirs(&root);
    let mut catalog = AssetCatalog::scan(&dirs);
    assert_eq!(catalog.list(AssetType::Room).len(), 2);
    // Add a new room
    fs::write(root.join("data/rooms/castle.ron"), "()").unwrap();
    catalog.rescan(&dirs);
    assert_eq!(catalog.list(AssetType::Room).len(), 3);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn scan_finds_python_scripts() {
    let root = setup_test_project("scripts_scan");
    let scripts_dir = root.join("scripts");
    fs::create_dir_all(&scripts_dir).unwrap();
    fs::write(scripts_dir.join("door_handler.py"), "# test script").unwrap();
    fs::write(scripts_dir.join("tavern_logic.py"), "# test script").unwrap();

    let dirs = make_scan_dirs(&root);
    let catalog = AssetCatalog::scan(&dirs);
    let scripts = catalog.list(AssetType::Script);
    assert_eq!(scripts.len(), 2);
    assert!(scripts.iter().any(|e| e.relative_path.contains("door_handler.py")));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn scan_finds_plugin_manifests() {
    let root = setup_test_project("plugins_scan");
    let plugin_dir = root.join("plugins").join("test_plugin");
    fs::create_dir_all(&plugin_dir).unwrap();
    fs::write(plugin_dir.join("plugin.toml"), "[plugin]\nname = \"test\"").unwrap();

    let dirs = make_scan_dirs(&root);
    let catalog = AssetCatalog::scan(&dirs);
    let plugins = catalog.list(AssetType::Plugin);
    assert_eq!(plugins.len(), 1);
    assert!(plugins[0].relative_path.contains("plugin.toml"));
    assert_eq!(plugins[0].asset_type, AssetType::Plugin);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn scan_finds_locale_files() {
    let root = setup_test_project("locales_scan");
    let locales_dir = root.join("locales");
    fs::create_dir_all(&locales_dir).unwrap();
    fs::write(locales_dir.join("en.toml"), "greeting = \"Hello\"").unwrap();
    fs::write(locales_dir.join("fr.toml"), "greeting = \"Bonjour\"").unwrap();

    let dirs = make_scan_dirs(&root);
    let catalog = AssetCatalog::scan(&dirs);
    let locales = catalog.list(AssetType::LocaleTable);
    assert_eq!(locales.len(), 2);
    assert!(locales.iter().all(|e| e.asset_type == AssetType::LocaleTable));
    let _ = fs::remove_dir_all(&root);
}
