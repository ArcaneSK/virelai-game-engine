use std::collections::HashMap;
use crate::input_state::{InputState, KeyCode, MouseButton};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum InputBinding {
    Key(KeyCode),
    Mouse(MouseButton),
}

pub struct ActionMap {
    bindings: HashMap<String, Vec<InputBinding>>,
}

impl ActionMap {
    pub fn new() -> Self {
        Self { bindings: HashMap::new() }
    }

    pub fn bind(&mut self, action: &str, binding: InputBinding) {
        self.bindings.entry(action.to_string()).or_default().push(binding);
    }

    pub fn is_action_pressed(&self, action: &str, input: &InputState) -> bool {
        let Some(bindings) = self.bindings.get(action) else { return false };
        bindings.iter().any(|b| match b {
            InputBinding::Key(key) => input.is_key_pressed(*key),
            InputBinding::Mouse(btn) => input.is_mouse_pressed(*btn),
        })
    }

    pub fn is_action_down(&self, action: &str, input: &InputState) -> bool {
        let Some(bindings) = self.bindings.get(action) else { return false };
        bindings.iter().any(|b| match b {
            InputBinding::Key(key) => input.is_key_down(*key),
            InputBinding::Mouse(btn) => input.is_mouse_down(*btn),
        })
    }
}

impl Default for ActionMap {
    fn default() -> Self {
        Self::new()
    }
}
