use std::collections::VecDeque;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Verb {
    Look,
    Take,
    #[default]
    Use,
    TalkTo,
}

impl fmt::Display for Verb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Look => write!(f, "Look"),
            Self::Take => write!(f, "Take"),
            Self::Use => write!(f, "Use"),
            Self::TalkTo => write!(f, "Talk"),
        }
    }
}

/// Asset types that support hot reload.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReloadedAssetType {
    Room,
    Dialog,
    Item,
    Script,
}

#[derive(Debug, Clone)]
pub enum EngineEvent {
    FlagChanged { key: String, value: bool },
    Shutdown,
    Custom { name: String, data: String },
    HotspotInteracted { hotspot_id: String },
    DialogStarted { character_id: String },
    DialogNodeReached { node_id: String, text: String },
    DialogChoiceSelected { choice_index: usize },
    DialogEnded { character_id: String },
    ItemPickedUp { item_id: String },
    ItemRemoved { item_id: String },
    ItemUsedOnHotspot { item_id: String, hotspot_id: String },
    VerbChanged { verb: Verb },
    /// An asset was hot-reloaded.
    AssetReloaded { path: String, asset_type: ReloadedAssetType },
    /// AI dialog generation started for a node.
    AIGenerationStarted { node_id: String },
    /// AI dialog generation failed (timeout, constraint violation, network error).
    AIGenerationFailed { node_id: String, reason: String },
    /// A room was entered (fired after new room is set up).
    RoomEntered { room_id: String },
    /// A room was exited (fired before transition begins).
    RoomExited { room_id: String },
    /// A plugin was successfully loaded.
    PluginLoaded { name: String, version: String },
    /// A plugin failed to load.
    PluginError { name: String, reason: String },
    /// Voice synthesis started for a dialog node.
    VoiceSynthStarted { node_id: String },
    /// Voice synthesis completed for a dialog node.
    VoiceSynthCompleted { node_id: String },
    /// Voice synthesis failed for a dialog node.
    VoiceSynthFailed { node_id: String, reason: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventResult {
    Continue,
    Consumed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EventPriority {
    System = 0,
    Plugin = 1,
    Script = 2,
}

type HandlerFn = Box<dyn FnMut(&EngineEvent) -> EventResult>;

struct Handler {
    priority: EventPriority,
    callback: HandlerFn,
    order: u64,
}

pub struct EventBus {
    handlers: Vec<Handler>,
    queue: VecDeque<EngineEvent>,
    next_order: u64,
}

impl EventBus {
    pub fn new() -> Self {
        Self {
            handlers: Vec::new(),
            queue: VecDeque::new(),
            next_order: 0,
        }
    }

    pub fn subscribe<F>(&mut self, priority: EventPriority, callback: F)
    where
        F: FnMut(&EngineEvent) -> EventResult + 'static,
    {
        let order = self.next_order;
        self.next_order += 1;
        self.handlers.push(Handler {
            priority,
            callback: Box::new(callback),
            order,
        });
        self.handlers.sort_by(|a, b| {
            a.priority.cmp(&b.priority).then(a.order.cmp(&b.order))
        });
    }

    pub fn emit(&mut self, event: EngineEvent) {
        self.queue.push_back(event);
    }

    /// Drain the event queue, returning all pending events without dispatching.
    /// The caller is responsible for dispatching each event via dispatch_to_handlers().
    pub fn dispatch_iter(&mut self) -> Vec<EngineEvent> {
        self.queue.drain(..).collect()
    }

    /// Dispatch a single event to all registered handlers (respecting priority and consumption).
    pub fn dispatch_to_handlers(&mut self, event: &EngineEvent) {
        for handler in self.handlers.iter_mut() {
            let result = (handler.callback)(event);
            if result == EventResult::Consumed {
                break;
            }
        }
    }

    pub fn dispatch(&mut self) {
        let events = self.dispatch_iter();
        for event in &events {
            self.dispatch_to_handlers(event);
        }
    }
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dispatch_iter_drains_queue() {
        let mut bus = EventBus::new();
        bus.emit(EngineEvent::FlagChanged { key: "a".into(), value: true });
        bus.emit(EngineEvent::FlagChanged { key: "b".into(), value: false });
        let events = bus.dispatch_iter();
        assert_eq!(events.len(), 2);
        // Queue should be empty after drain
        let events2 = bus.dispatch_iter();
        assert_eq!(events2.len(), 0);
    }

    #[test]
    fn dispatch_to_handlers_runs_handlers() {
        let mut bus = EventBus::new();
        let fired = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let fired_clone = fired.clone();
        bus.subscribe(EventPriority::System, move |_event| {
            fired_clone.store(true, std::sync::atomic::Ordering::SeqCst);
            EventResult::Continue
        });
        let event = EngineEvent::FlagChanged { key: "test".into(), value: true };
        bus.dispatch_to_handlers(&event);
        assert!(fired.load(std::sync::atomic::Ordering::SeqCst));
    }

    #[test]
    fn dispatch_to_handlers_respects_consumption() {
        let mut bus = EventBus::new();
        let second_fired = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let second_clone = second_fired.clone();
        bus.subscribe(EventPriority::System, |_| EventResult::Consumed);
        bus.subscribe(EventPriority::Plugin, move |_| {
            second_clone.store(true, std::sync::atomic::Ordering::SeqCst);
            EventResult::Continue
        });
        let event = EngineEvent::FlagChanged { key: "x".into(), value: true };
        bus.dispatch_to_handlers(&event);
        assert!(!second_fired.load(std::sync::atomic::Ordering::SeqCst));
    }

    #[test]
    fn dispatch_backward_compat() {
        let mut bus = EventBus::new();
        let count = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(0));
        let count_clone = count.clone();
        bus.subscribe(EventPriority::System, move |_| {
            count_clone.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            EventResult::Continue
        });
        bus.emit(EngineEvent::FlagChanged { key: "a".into(), value: true });
        bus.emit(EngineEvent::FlagChanged { key: "b".into(), value: false });
        bus.dispatch(); // old API still works
        assert_eq!(count.load(std::sync::atomic::Ordering::SeqCst), 2);
    }
}
