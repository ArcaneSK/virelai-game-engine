/// Player inventory — holds a list of item IDs.
pub struct Inventory {
    items: Vec<String>,
}

impl Inventory {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    /// Add an item by ID. Does nothing if the item is already present.
    pub fn add(&mut self, id: &str) {
        if !self.has(id) {
            self.items.push(id.to_string());
        }
    }

    /// Remove an item by ID. Returns true if the item was found and removed.
    pub fn remove(&mut self, id: &str) -> bool {
        if let Some(pos) = self.items.iter().position(|item| item == id) {
            self.items.remove(pos);
            true
        } else {
            false
        }
    }

    /// Check if an item is in the inventory.
    pub fn has(&self, id: &str) -> bool {
        self.items.iter().any(|item| item == id)
    }

    /// Get all item IDs.
    pub fn items(&self) -> &[String] {
        &self.items
    }

    /// Get the number of items.
    pub fn count(&self) -> usize {
        self.items.len()
    }
}

impl Default for Inventory {
    fn default() -> Self {
        Self::new()
    }
}
