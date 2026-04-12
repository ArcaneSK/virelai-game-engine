use virelai_inventory::inventory::Inventory;

#[test]
fn new_inventory_is_empty() {
    let inv = Inventory::new();
    assert_eq!(inv.count(), 0);
    assert!(inv.items().is_empty());
}

#[test]
fn add_item() {
    let mut inv = Inventory::new();
    inv.add("rusty_key");
    assert_eq!(inv.count(), 1);
    assert!(inv.has("rusty_key"));
}

#[test]
fn add_multiple_items() {
    let mut inv = Inventory::new();
    inv.add("rusty_key");
    inv.add("oil_can");
    assert_eq!(inv.count(), 2);
    assert!(inv.has("rusty_key"));
    assert!(inv.has("oil_can"));
}

#[test]
fn remove_item() {
    let mut inv = Inventory::new();
    inv.add("rusty_key");
    assert!(inv.remove("rusty_key"));
    assert!(!inv.has("rusty_key"));
    assert_eq!(inv.count(), 0);
}

#[test]
fn remove_nonexistent_returns_false() {
    let mut inv = Inventory::new();
    assert!(!inv.remove("nonexistent"));
}

#[test]
fn has_returns_false_for_missing() {
    let inv = Inventory::new();
    assert!(!inv.has("nonexistent"));
}

#[test]
fn items_returns_all_ids() {
    let mut inv = Inventory::new();
    inv.add("rusty_key");
    inv.add("oil_can");
    let items = inv.items();
    assert_eq!(items.len(), 2);
    assert!(items.contains(&"rusty_key".to_string()));
    assert!(items.contains(&"oil_can".to_string()));
}

#[test]
fn add_duplicate_does_not_double() {
    let mut inv = Inventory::new();
    inv.add("rusty_key");
    inv.add("rusty_key");
    assert_eq!(inv.count(), 1);
}
