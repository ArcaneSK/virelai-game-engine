use std::collections::HashMap;
use virelai_core::FlagStore;
use crate::dialog::{DialogChoice, DialogFile, DialogNode, NodeType};

pub struct DialogEngine {
    dialogs: HashMap<String, DialogFile>,
}

impl DialogEngine {
    pub fn new() -> Self {
        Self { dialogs: HashMap::new() }
    }

    pub fn load_from_toml(&mut self, toml_str: &str) -> Result<String, String> {
        let file = DialogFile::from_toml(toml_str)?;
        let id = file.meta.character_id.clone();
        self.dialogs.insert(id.clone(), file);
        Ok(id)
    }

    pub fn load_file(&mut self, path: &std::path::Path) -> Result<String, String> {
        let contents = std::fs::read_to_string(path)
            .map_err(|e| format!("Failed to read dialog file {}: {e}", path.display()))?;
        self.load_from_toml(&contents)
    }

    pub fn start_dialog(&self, character_id: &str, start_node_id: &str) -> Option<DialogState> {
        let file = self.dialogs.get(character_id)?;
        file.find_node(start_node_id)?;
        Some(DialogState {
            character_id: character_id.to_string(),
            current_node_id: start_node_id.to_string(),
            finished: false,
        })
    }

    pub fn get_node(&self, character_id: &str, node_id: &str) -> Option<&DialogNode> {
        self.dialogs.get(character_id).and_then(|file| file.find_node(node_id))
    }

    pub fn get_dialog_file(&self, character_id: &str) -> Option<&DialogFile> {
        self.dialogs.get(character_id)
    }

    pub fn available_choices<'a>(
        &self,
        node: &'a DialogNode,
        flags: &FlagStore,
    ) -> Vec<(usize, &'a DialogChoice)> {
        node.choices.iter().enumerate()
            .filter(|(_, choice)| flags.check_all(&choice.requires))
            .collect()
    }
}

impl Default for DialogEngine {
    fn default() -> Self { Self::new() }
}

pub struct DialogState {
    pub character_id: String,
    pub current_node_id: String,
    pub finished: bool,
}

impl DialogState {
    pub fn advance(&mut self, choice_index: usize, engine: &DialogEngine) {
        if self.finished { return; }

        let node = match engine.get_node(&self.character_id, &self.current_node_id) {
            Some(n) => n,
            None => { self.finished = true; return; }
        };

        let next_id = match node.node_type {
            NodeType::Say | NodeType::Ai => node.next.clone(),
            NodeType::Choice => node.choices.get(choice_index).map(|c| c.next.clone()),
        };

        match next_id {
            Some(id) => {
                if engine.get_node(&self.character_id, &id).is_some() {
                    self.current_node_id = id;
                } else {
                    self.finished = true;
                }
            }
            None => { self.finished = true; }
        }
    }
}
