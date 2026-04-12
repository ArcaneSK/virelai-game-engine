use std::collections::HashMap;

/// A single exchange in a dialog conversation.
#[derive(Debug, Clone)]
pub struct DialogTurn {
    pub speaker: String,
    pub text: String,
}

/// Context assembled by the game loop and passed to the AI crate for prompt building.
/// Uses plain types only -- no dependency on virelai_dialog types.
pub struct AIContext {
    pub character_id: String,
    pub personality: String,
    pub speech_style: String,
    pub knowledge: Vec<String>,
    pub secrets: Vec<String>,
    pub conversation_history: Vec<DialogTurn>,
    pub game_flags: HashMap<String, bool>,
    pub player_inventory: Vec<String>,
    pub node_constraints: Option<String>,
}

/// The request payload passed to the AIBackend.
pub struct AIRequest {
    pub system_prompt: String,
    pub user_prompt: String,
    pub max_tokens: u32,
}

/// Maximum number of conversation turns included in the prompt.
const MAX_HISTORY_TURNS: usize = 20;

impl AIContext {
    /// Build system and user prompts from the context.
    pub fn build_request(&self, max_tokens: u32) -> AIRequest {
        let system_prompt = self.build_system_prompt();
        let user_prompt = self.build_user_prompt();
        AIRequest {
            system_prompt,
            user_prompt,
            max_tokens,
        }
    }

    fn build_system_prompt(&self) -> String {
        let mut parts = Vec::new();
        parts.push(format!("You are roleplaying as {}.", self.character_id));
        parts.push(format!("Personality: {}", self.personality));
        parts.push(format!("Speech style: {}", self.speech_style));

        if !self.knowledge.is_empty() {
            parts.push(format!("You know about: {}", self.knowledge.join(", ")));
        }

        if !self.secrets.is_empty() {
            parts.push(format!("NEVER reveal these secrets: {}", self.secrets.join(", ")));
        }

        if let Some(constraints) = &self.node_constraints {
            parts.push(constraints.clone());
        }

        parts.push("Respond in character. Keep your response concise.".to_string());
        parts.join("\n")
    }

    fn build_user_prompt(&self) -> String {
        let mut parts = Vec::new();

        // Conversation history (last N turns)
        if !self.conversation_history.is_empty() {
            parts.push("[Conversation so far]".to_string());
            let start = if self.conversation_history.len() > MAX_HISTORY_TURNS {
                self.conversation_history.len() - MAX_HISTORY_TURNS
            } else {
                0
            };
            for turn in &self.conversation_history[start..] {
                parts.push(format!("{}: {}", turn.speaker, turn.text));
            }
            parts.push(String::new()); // blank line
        }

        // Game context
        parts.push("[Game context]".to_string());

        if !self.player_inventory.is_empty() {
            parts.push(format!("The player has: {}", self.player_inventory.join(", ")));
        }

        let true_flags: Vec<&String> = self.game_flags.iter()
            .filter(|(_, v)| **v)
            .map(|(k, _)| k)
            .collect();
        if !true_flags.is_empty() {
            let mut sorted = true_flags;
            sorted.sort();
            let flag_strs: Vec<&str> = sorted.iter().map(|s| s.as_str()).collect();
            parts.push(format!("Story state: {}", flag_strs.join(", ")));
        }

        parts.push(String::new());
        parts.push("Continue the conversation in character.".to_string());
        parts.join("\n")
    }
}
