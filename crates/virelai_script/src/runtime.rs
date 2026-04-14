use std::collections::HashMap;
use std::path::Path;

use virelai_core::events::EngineEvent;

use crate::actions::ScriptAction;

/// Data passed to Python handlers for each event.
/// Fields match the EngineEvent variant -- accessing a field that doesn't
/// exist for this event type returns None.
#[derive(Debug, Clone, Default)]
pub struct EventData {
    pub event_name: String,
    pub fields: HashMap<String, EventValue>,
}

/// Value types that can appear in event data.
#[derive(Debug, Clone)]
pub enum EventValue {
    String(String),
    Bool(bool),
    Int(i64),
    Float(f64),
}

impl EventData {
    pub fn new(event_name: &str) -> Self {
        Self {
            event_name: event_name.to_string(),
            fields: HashMap::new(),
        }
    }

    pub fn with_string(mut self, key: &str, value: &str) -> Self {
        self.fields.insert(key.to_string(), EventValue::String(value.to_string()));
        self
    }

    pub fn with_bool(mut self, key: &str, value: bool) -> Self {
        self.fields.insert(key.to_string(), EventValue::Bool(value));
        self
    }

    pub fn with_int(mut self, key: &str, value: i64) -> Self {
        self.fields.insert(key.to_string(), EventValue::Int(value));
        self
    }
}

/// Trait for Python runtime implementations.
/// PyO3Runtime (CPython) and RustPythonRuntime both implement this.
pub trait ScriptRuntime: Send {
    /// Load a Python script file. Executes the file, registering any @on_event handlers.
    fn load_script(&mut self, path: &Path) -> Result<(), String>;

    /// Reload a script: unregister old handlers, re-execute file, register new handlers.
    /// On failure (syntax error), keeps previous handlers and returns Err.
    fn reload_script(&mut self, path: &Path) -> Result<(), String>;

    /// Dispatch an event to all registered Python handlers.
    /// Returns the ScriptActions collected from all handler executions.
    /// If a handler throws an exception, its pending actions are discarded.
    fn dispatch_event(&mut self, event_name: &str, event_data: &EventData) -> Vec<ScriptAction>;

    /// Evaluate a Python expression/statement. Returns the string repr of the result.
    /// Used by the debug console `py` command.
    fn evaluate(&mut self, code: &str) -> Result<String, String>;

    /// Execute Python code AND drain the action buffer, returning any queued actions.
    /// Used by the debug console `py exec` command so that mutations are applied.
    fn execute(&mut self, code: &str) -> Result<Vec<ScriptAction>, String>;

    /// List all registered handlers as (event_name, script_path) pairs.
    fn registered_handlers(&self) -> Vec<(String, String)>;
}

/// Convert an EngineEvent to the event name string and EventData for Python dispatch.
/// Uses explicit match arms (no wildcard) so the compiler warns on new variants.
pub fn event_to_data(event: &EngineEvent) -> Option<(String, EventData)> {
    match event {
        EngineEvent::HotspotInteracted { hotspot_id } => Some((
            "hotspot.interact".into(),
            EventData::new("hotspot.interact").with_string("hotspot_id", hotspot_id),
        )),
        EngineEvent::DialogStarted { character_id } => Some((
            "dialog.start".into(),
            EventData::new("dialog.start").with_string("character_id", character_id),
        )),
        EngineEvent::DialogEnded { character_id } => Some((
            "dialog.end".into(),
            EventData::new("dialog.end").with_string("character_id", character_id),
        )),
        EngineEvent::DialogChoiceSelected { choice_index } => Some((
            "dialog.choice".into(),
            EventData::new("dialog.choice").with_int("choice_index", *choice_index as i64),
        )),
        EngineEvent::DialogNodeReached { node_id, text } => Some((
            "dialog.node".into(),
            EventData::new("dialog.node")
                .with_string("node_id", node_id)
                .with_string("text", text),
        )),
        EngineEvent::ItemPickedUp { item_id } => Some((
            "item.pickup".into(),
            EventData::new("item.pickup").with_string("item_id", item_id),
        )),
        EngineEvent::ItemRemoved { item_id } => Some((
            "item.remove".into(),
            EventData::new("item.remove").with_string("item_id", item_id),
        )),
        EngineEvent::ItemUsedOnHotspot { item_id, hotspot_id } => Some((
            "item.use".into(),
            EventData::new("item.use")
                .with_string("item_id", item_id)
                .with_string("hotspot_id", hotspot_id),
        )),
        EngineEvent::FlagChanged { key, value } => Some((
            "flag.changed".into(),
            EventData::new("flag.changed")
                .with_string("key", key)
                .with_bool("value", *value),
        )),
        EngineEvent::VerbChanged { verb } => Some((
            "verb.changed".into(),
            EventData::new("verb.changed").with_string("verb", &verb.to_string()),
        )),
        EngineEvent::RoomEntered { room_id } => Some((
            "room.enter".into(),
            EventData::new("room.enter").with_string("room_id", room_id),
        )),
        EngineEvent::RoomExited { room_id } => Some((
            "room.exit".into(),
            EventData::new("room.exit").with_string("room_id", room_id),
        )),
        EngineEvent::AssetReloaded { path, asset_type } => Some((
            "asset.reloaded".into(),
            EventData::new("asset.reloaded")
                .with_string("path", path)
                .with_string("asset_type", &format!("{:?}", asset_type)),
        )),
        // Events not exposed to scripts -- listed explicitly so the compiler
        // warns when new EngineEvent variants are added.
        EngineEvent::AIGenerationStarted { .. } => None,
        EngineEvent::AIGenerationFailed { .. } => None,
        EngineEvent::Shutdown => None,
        EngineEvent::Custom { .. } => None,
        EngineEvent::PluginLoaded { .. } => None,
        EngineEvent::PluginError { .. } => None,
        EngineEvent::VoiceSynthStarted { .. } => None,
        EngineEvent::VoiceSynthCompleted { .. } => None,
        EngineEvent::VoiceSynthFailed { .. } => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use virelai_core::events::{ReloadedAssetType, Verb};

    #[test]
    fn event_to_data_hotspot_interact() {
        let event = EngineEvent::HotspotInteracted { hotspot_id: "door".into() };
        let (name, data) = event_to_data(&event).unwrap();
        assert_eq!(name, "hotspot.interact");
        assert_eq!(data.event_name, "hotspot.interact");
        match data.fields.get("hotspot_id") {
            Some(EventValue::String(s)) => assert_eq!(s, "door"),
            other => panic!("Expected String, got {:?}", other),
        }
    }

    #[test]
    fn event_to_data_dialog_started() {
        let event = EngineEvent::DialogStarted { character_id: "npc".into() };
        let (name, data) = event_to_data(&event).unwrap();
        assert_eq!(name, "dialog.start");
        match data.fields.get("character_id") {
            Some(EventValue::String(s)) => assert_eq!(s, "npc"),
            other => panic!("Expected String, got {:?}", other),
        }
    }

    #[test]
    fn event_to_data_dialog_ended() {
        let event = EngineEvent::DialogEnded { character_id: "npc".into() };
        let (name, _data) = event_to_data(&event).unwrap();
        assert_eq!(name, "dialog.end");
    }

    #[test]
    fn event_to_data_dialog_choice() {
        let event = EngineEvent::DialogChoiceSelected { choice_index: 2 };
        let (name, data) = event_to_data(&event).unwrap();
        assert_eq!(name, "dialog.choice");
        match data.fields.get("choice_index") {
            Some(EventValue::Int(i)) => assert_eq!(*i, 2),
            other => panic!("Expected Int, got {:?}", other),
        }
    }

    #[test]
    fn event_to_data_dialog_node() {
        let event = EngineEvent::DialogNodeReached { node_id: "n1".into(), text: "Hello".into() };
        let (name, data) = event_to_data(&event).unwrap();
        assert_eq!(name, "dialog.node");
        assert!(data.fields.contains_key("node_id"));
        assert!(data.fields.contains_key("text"));
    }

    #[test]
    fn event_to_data_item_pickup() {
        let event = EngineEvent::ItemPickedUp { item_id: "sword".into() };
        let (name, _) = event_to_data(&event).unwrap();
        assert_eq!(name, "item.pickup");
    }

    #[test]
    fn event_to_data_item_removed() {
        let event = EngineEvent::ItemRemoved { item_id: "key".into() };
        let (name, _) = event_to_data(&event).unwrap();
        assert_eq!(name, "item.remove");
    }

    #[test]
    fn event_to_data_item_used_on_hotspot() {
        let event = EngineEvent::ItemUsedOnHotspot { item_id: "key".into(), hotspot_id: "door".into() };
        let (name, data) = event_to_data(&event).unwrap();
        assert_eq!(name, "item.use");
        assert!(data.fields.contains_key("item_id"));
        assert!(data.fields.contains_key("hotspot_id"));
    }

    #[test]
    fn event_to_data_flag_changed() {
        let event = EngineEvent::FlagChanged { key: "has_key".into(), value: true };
        let (name, data) = event_to_data(&event).unwrap();
        assert_eq!(name, "flag.changed");
        match data.fields.get("value") {
            Some(EventValue::Bool(b)) => assert_eq!(*b, true),
            other => panic!("Expected Bool, got {:?}", other),
        }
    }

    #[test]
    fn event_to_data_verb_changed() {
        let event = EngineEvent::VerbChanged { verb: Verb::Look };
        let (name, data) = event_to_data(&event).unwrap();
        assert_eq!(name, "verb.changed");
        match data.fields.get("verb") {
            Some(EventValue::String(s)) => assert_eq!(s, "Look"),
            other => panic!("Expected String, got {:?}", other),
        }
    }

    #[test]
    fn event_to_data_room_enter_exit() {
        let enter = EngineEvent::RoomEntered { room_id: "tavern".into() };
        let exit = EngineEvent::RoomExited { room_id: "tavern".into() };
        assert_eq!(event_to_data(&enter).unwrap().0, "room.enter");
        assert_eq!(event_to_data(&exit).unwrap().0, "room.exit");
    }

    #[test]
    fn event_to_data_asset_reloaded() {
        let event = EngineEvent::AssetReloaded {
            path: "scripts/test.py".into(),
            asset_type: ReloadedAssetType::Script,
        };
        let (name, data) = event_to_data(&event).unwrap();
        assert_eq!(name, "asset.reloaded");
        assert!(data.fields.contains_key("path"));
        assert!(data.fields.contains_key("asset_type"));
    }

    #[test]
    fn event_to_data_returns_none_for_internal_events() {
        assert!(event_to_data(&EngineEvent::Shutdown).is_none());
        assert!(event_to_data(&EngineEvent::Custom { name: "x".into(), data: "y".into() }).is_none());
        assert!(event_to_data(&EngineEvent::AIGenerationStarted { node_id: "n1".into() }).is_none());
        assert!(event_to_data(&EngineEvent::AIGenerationFailed {
            node_id: "n1".into(), reason: "timeout".into()
        }).is_none());
        assert!(event_to_data(&EngineEvent::PluginLoaded {
            name: "test".into(), version: "1.0".into()
        }).is_none());
        assert!(event_to_data(&EngineEvent::PluginError {
            name: "test".into(), reason: "bad manifest".into()
        }).is_none());
        assert!(event_to_data(&EngineEvent::VoiceSynthStarted {
            node_id: "n1".into()
        }).is_none());
        assert!(event_to_data(&EngineEvent::VoiceSynthCompleted {
            node_id: "n1".into()
        }).is_none());
        assert!(event_to_data(&EngineEvent::VoiceSynthFailed {
            node_id: "n1".into(), reason: "timeout".into()
        }).is_none());
    }
}
