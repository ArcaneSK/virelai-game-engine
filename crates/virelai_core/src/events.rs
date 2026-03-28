use std::collections::VecDeque;

/// Engine events — the typed messages that flow through the event bus.
#[derive(Debug, Clone)]
pub enum EngineEvent {
    /// A game flag was set or cleared.
    FlagChanged { key: String, value: bool },
    /// Engine is shutting down.
    Shutdown,
    /// Custom event for plugins/scripts.
    Custom { name: String, data: String },
}

/// Result returned by event handlers to control propagation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventResult {
    Continue,
    Consumed,
}

/// Priority levels for event handlers. Higher priority dispatches first.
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

/// Synchronous event bus with priority-based dispatch.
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

    pub fn dispatch(&mut self) {
        let events: Vec<EngineEvent> = self.queue.drain(..).collect();
        for event in &events {
            for handler in self.handlers.iter_mut() {
                let result = (handler.callback)(event);
                if result == EventResult::Consumed {
                    break;
                }
            }
        }
    }
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new()
    }
}
