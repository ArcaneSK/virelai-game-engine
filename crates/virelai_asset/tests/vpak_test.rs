use std::fs;
use virelai_asset::vpak::{VpakWriter, VpakReader};

fn temp_vpak_path(suffix: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("virelai_vpak_test_{}.vpak", suffix))
}

// ── Task 9: VpakWriter tests ──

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

// ── Task 10: VpakReader tests ──

#[test]
fn reader_open_valid_file() {
    let path = temp_vpak_path("reader_open");
    let _ = fs::remove_file(&path);

    let mut writer = VpakWriter::new(&path).unwrap();
    writer.add_file("test.txt", b"hello world").unwrap();
    writer.finish().unwrap();

    let reader = VpakReader::open(&path);
    assert!(reader.is_ok());

    let _ = fs::remove_file(&path);
}

#[test]
fn reader_open_nonexistent_file() {
    let path = temp_vpak_path("reader_nonexistent_abc123");
    let _ = fs::remove_file(&path);
    assert!(VpakReader::open(&path).is_err());
}

#[test]
fn reader_read_entry_round_trip() {
    let path = temp_vpak_path("reader_roundtrip");
    let _ = fs::remove_file(&path);

    let original_data = b"(id: \"tavern\", background_color: (0.3, 0.2, 0.15, 1.0))";

    let mut writer = VpakWriter::new(&path).unwrap();
    writer.add_file("rooms/tavern.ron", original_data).unwrap();
    writer.finish().unwrap();

    let mut reader = VpakReader::open(&path).unwrap();
    let data = reader.read_entry("rooms/tavern.ron");
    assert!(data.is_some());
    assert_eq!(data.unwrap(), original_data.to_vec());

    let _ = fs::remove_file(&path);
}

#[test]
fn reader_read_multiple_entries_round_trip() {
    let path = temp_vpak_path("reader_multi_roundtrip");
    let _ = fs::remove_file(&path);

    let room_data = b"room data content";
    let dialog_data = b"dialog data content";
    let item_data = b"item data content";

    let mut writer = VpakWriter::new(&path).unwrap();
    writer.add_file("rooms/tavern.ron", room_data).unwrap();
    writer.add_file("dialogs/innkeeper.toml", dialog_data).unwrap();
    writer.add_file("items/key.toml", item_data).unwrap();
    writer.finish().unwrap();

    let mut reader = VpakReader::open(&path).unwrap();
    assert_eq!(reader.read_entry("rooms/tavern.ron").unwrap(), room_data.to_vec());
    assert_eq!(reader.read_entry("dialogs/innkeeper.toml").unwrap(), dialog_data.to_vec());
    assert_eq!(reader.read_entry("items/key.toml").unwrap(), item_data.to_vec());

    let _ = fs::remove_file(&path);
}

#[test]
fn reader_missing_entry_returns_none() {
    let path = temp_vpak_path("reader_missing");
    let _ = fs::remove_file(&path);

    let mut writer = VpakWriter::new(&path).unwrap();
    writer.add_file("test.txt", b"hello").unwrap();
    writer.finish().unwrap();

    let mut reader = VpakReader::open(&path).unwrap();
    assert!(reader.read_entry("nonexistent.txt").is_none());

    let _ = fs::remove_file(&path);
}

#[test]
fn reader_list_entries() {
    let path = temp_vpak_path("reader_list");
    let _ = fs::remove_file(&path);

    let mut writer = VpakWriter::new(&path).unwrap();
    writer.add_file("a.txt", b"aaa").unwrap();
    writer.add_file("b.txt", b"bbb").unwrap();
    writer.add_file("c.txt", b"ccc").unwrap();
    writer.finish().unwrap();

    let reader = VpakReader::open(&path).unwrap();
    let mut entries = reader.list_entries();
    entries.sort();
    assert_eq!(entries, vec!["a.txt", "b.txt", "c.txt"]);

    let _ = fs::remove_file(&path);
}

#[test]
fn reader_contains() {
    let path = temp_vpak_path("reader_contains");
    let _ = fs::remove_file(&path);

    let mut writer = VpakWriter::new(&path).unwrap();
    writer.add_file("rooms/tavern.ron", b"data").unwrap();
    writer.finish().unwrap();

    let reader = VpakReader::open(&path).unwrap();
    assert!(reader.contains("rooms/tavern.ron"));
    assert!(!reader.contains("rooms/other.ron"));

    let _ = fs::remove_file(&path);
}

#[test]
fn reader_rejects_invalid_magic() {
    let path = temp_vpak_path("reader_bad_magic");
    let _ = fs::remove_file(&path);

    // Write a file with wrong magic bytes
    fs::write(&path, b"NOPE0000000000000000").unwrap();
    let result = VpakReader::open(&path);
    let err = match result {
        Err(e) => e,
        Ok(_) => panic!("Expected error for invalid magic"),
    };
    assert!(err.contains("magic"));

    let _ = fs::remove_file(&path);
}

#[test]
fn round_trip_large_data() {
    let path = temp_vpak_path("reader_large");
    let _ = fs::remove_file(&path);

    // Create a larger payload to exercise compression
    let large_data: Vec<u8> = (0..10_000).map(|i| (i % 256) as u8).collect();

    let mut writer = VpakWriter::new(&path).unwrap();
    writer.add_file("large.bin", &large_data).unwrap();
    writer.finish().unwrap();

    let mut reader = VpakReader::open(&path).unwrap();
    let read_back = reader.read_entry("large.bin").unwrap();
    assert_eq!(read_back, large_data);

    let _ = fs::remove_file(&path);
}
