use std::collections::HashMap;
use virelai_core::{Rect, Vector2};

pub struct Hotspot {
    pub id: String,
    pub name: String,
    pub region: Rect,
    pub walk_to: Option<Vector2>,
    pub actions: HashMap<String, String>,
    pub dialog_ref: Option<String>,
    pub pickup_item: Option<String>,
    pub visible_when: Vec<String>,
    pub interactable_when: Vec<String>,
    pub script_hooks: Option<String>,
}

pub struct HotspotMap {
    hotspots: Vec<Hotspot>,
}

impl HotspotMap {
    pub fn new(hotspots: Vec<Hotspot>) -> Self {
        Self { hotspots }
    }

    pub fn len(&self) -> usize {
        self.hotspots.len()
    }

    pub fn is_empty(&self) -> bool {
        self.hotspots.is_empty()
    }

    pub fn hotspot_at(&self, point: Vector2) -> Option<&Hotspot> {
        self.hotspots.iter().find(|hs| hs.region.contains(point))
    }

    pub fn by_id(&self, id: &str) -> Option<&Hotspot> {
        self.hotspots.iter().find(|hs| hs.id == id)
    }

    /// Iterate over all hotspots.
    pub fn iter(&self) -> std::slice::Iter<'_, Hotspot> {
        self.hotspots.iter()
    }
}
