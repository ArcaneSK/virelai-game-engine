use std::collections::HashMap;

/// A registered event handler from a Python script.
#[derive(Debug, Clone)]
pub struct HandlerEntry {
    /// Source script file (for hot reload tracking).
    pub script_path: String,
    /// Python function name (for debugging/display).
    pub handler_name: String,
}

/// Registry of Python event handlers, keyed by event name.
pub struct HandlerRegistry {
    handlers: HashMap<String, Vec<HandlerEntry>>,
}

impl HandlerRegistry {
    pub fn new() -> Self {
        Self { handlers: HashMap::new() }
    }

    /// Register a handler for an event.
    pub fn register(&mut self, event_name: &str, script_path: &str, handler_name: &str) {
        self.handlers
            .entry(event_name.to_string())
            .or_default()
            .push(HandlerEntry {
                script_path: script_path.to_string(),
                handler_name: handler_name.to_string(),
            });
    }

    /// Remove all handlers registered by a specific script. Returns count removed.
    pub fn unregister_by_script(&mut self, script_path: &str) -> usize {
        let mut removed = 0;
        for handlers in self.handlers.values_mut() {
            let before = handlers.len();
            handlers.retain(|h| h.script_path != script_path);
            removed += before - handlers.len();
        }
        // Remove empty event keys
        self.handlers.retain(|_, v| !v.is_empty());
        removed
    }

    /// Get all handlers for a specific event.
    pub fn handlers_for(&self, event_name: &str) -> &[HandlerEntry] {
        self.handlers.get(event_name).map(|v| v.as_slice()).unwrap_or(&[])
    }

    /// List all registered handlers as (event_name, script_path, handler_name) tuples.
    pub fn list_handlers(&self) -> Vec<(String, String, String)> {
        let mut result = Vec::new();
        for (event, handlers) in &self.handlers {
            for h in handlers {
                result.push((event.clone(), h.script_path.clone(), h.handler_name.clone()));
            }
        }
        result
    }

    /// Count handlers registered by a specific script.
    pub fn handler_count_for_script(&self, script_path: &str) -> usize {
        self.handlers.values()
            .flat_map(|v| v.iter())
            .filter(|h| h.script_path == script_path)
            .count()
    }
}

impl Default for HandlerRegistry {
    fn default() -> Self {
        Self::new()
    }
}
