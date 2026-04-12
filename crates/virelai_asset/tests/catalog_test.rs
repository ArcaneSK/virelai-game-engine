use std::fs;
use std::path::PathBuf;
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

#[test]
fn scan_finds_all_types() {
    let root = setup_test_project("scan");
    let catalog = AssetCatalog::scan(
        &root,
        &root.join("data/rooms"),
        &root.join("dialogs"),
        &root.join("data/items"),
        &root.join("art"),
        &root.join("audio"),
    );
    assert_eq!(catalog.count(), 7);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn list_by_type() {
    let root = setup_test_project("list");
    let catalog = AssetCatalog::scan(
        &root,
        &root.join("data/rooms"),
        &root.join("dialogs"),
        &root.join("data/items"),
        &root.join("art"),
        &root.join("audio"),
    );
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
    let catalog = AssetCatalog::scan(
        &root,
        &root.join("data/rooms"),
        &root.join("dialogs"),
        &root.join("data/items"),
        &root.join("art"),
        &root.join("audio"),
    );
    let entry = catalog.find("data/rooms/tavern.ron");
    assert!(entry.is_some());
    assert_eq!(entry.unwrap().asset_type, AssetType::Room);
    assert!(catalog.find("nonexistent.ron").is_none());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn rescan_picks_up_new_files() {
    let root = setup_test_project("rescan");
    let mut catalog = AssetCatalog::scan(
        &root,
        &root.join("data/rooms"),
        &root.join("dialogs"),
        &root.join("data/items"),
        &root.join("art"),
        &root.join("audio"),
    );
    assert_eq!(catalog.list(AssetType::Room).len(), 2);
    // Add a new room
    fs::write(root.join("data/rooms/castle.ron"), "()").unwrap();
    catalog.rescan(
        &root,
        &root.join("data/rooms"),
        &root.join("dialogs"),
        &root.join("data/items"),
        &root.join("art"),
        &root.join("audio"),
    );
    assert_eq!(catalog.list(AssetType::Room).len(), 3);
    let _ = fs::remove_dir_all(&root);
}
