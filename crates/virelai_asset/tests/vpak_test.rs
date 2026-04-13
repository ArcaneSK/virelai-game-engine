use std::fs;
use virelai_asset::vpak::VpakWriter;

fn temp_vpak_path(suffix: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("virelai_vpak_test_{}.vpak", suffix))
}

#[test]
fn writer_creates_file() {
    let path = temp_vpak_path("writer_creates");
    let _ = fs::remove_file(&path);

    let writer = VpakWriter::new(&path).unwrap();
    writer.finish().unwrap();

    assert!(path.exists());
    let meta = fs::metadata(&path).unwrap();
    assert!(meta.len() > 0);

    let _ = fs::remove_file(&path);
}

#[test]
fn writer_add_single_entry() {
    let path = temp_vpak_path("writer_single");
    let _ = fs::remove_file(&path);

    let mut writer = VpakWriter::new(&path).unwrap();
    writer.add_file("rooms/tavern.ron", b"(id: \"tavern\")").unwrap();
    writer.finish().unwrap();

    let meta = fs::metadata(&path).unwrap();
    // Header (20) + compressed data + compressed manifest > 20
    assert!(meta.len() > 20);

    let _ = fs::remove_file(&path);
}

#[test]
fn writer_add_multiple_entries() {
    let path = temp_vpak_path("writer_multi");
    let _ = fs::remove_file(&path);

    let mut writer = VpakWriter::new(&path).unwrap();
    writer.add_file("rooms/tavern.ron", b"(id: \"tavern\")").unwrap();
    writer.add_file("dialogs/innkeeper.toml", b"[meta]\ncharacter_id = \"innkeeper\"").unwrap();
    writer.add_file("items/key.toml", b"[item]\nid = \"key\"").unwrap();
    writer.finish().unwrap();

    assert!(path.exists());

    let _ = fs::remove_file(&path);
}
