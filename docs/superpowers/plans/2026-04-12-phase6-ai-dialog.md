# Phase 6: AI Dialog — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add AI-powered dialog generation via HTTP API backend with character profiles, constraint validation, fallback to scripted text, and per-node enable/disable.

**Architecture:** New virelai_ai crate with AIBackend trait + HttpBackend implementation. Background AI worker thread communicates with the synchronous game loop via mpsc channels. DialogNode extended with Ai node type, fallback, constraints, enabled fields. AIContext assembled from game state for prompt building.

**Tech Stack:** Rust 2021, `reqwest` (blocking HTTP client), `serde_json`, existing dialog/flag/inventory systems.

---

## File Structure

```
crates/
  virelai_ai/
    Cargo.toml
    src/
      lib.rs            # Re-exports
      backend.rs        # AIBackend trait, HttpBackend, AIRequest, AIError
      context.rs        # AIContext, DialogTurn, prompt building
      validation.rs     # validate_response() -- secrets filter, empty check
      generation.rs     # generate_response() -- orchestrates context -> backend -> validation
    tests/
      context_test.rs   # Prompt assembly tests
      validation_test.rs # Constraint checking tests
      backend_test.rs   # HttpBackend parsing tests (mock responses)
  virelai_dialog/src/
    dialog.rs           # Extended: AIProfile, new NodeType::Ai, new DialogNode fields
  virelai_project/src/
    config.rs           # Extended: AIConfig added to ProjectConfig
  virelai_core/src/
    events.rs           # Extended: AIGenerationStarted, AIGenerationFailed
test_data/
  dialogs/
    innkeeper.toml      # Updated with ai_profile + AI nodes
src/
  main.rs               # Extended: AI thread, waiting_for_ai, conversation history
```

---

### Task 1: Crate Setup & Dependencies

**Files:**
- Modify: `Cargo.toml` (workspace root)
- Create: `crates/virelai_ai/Cargo.toml`
- Create: `crates/virelai_ai/src/lib.rs`
- Create: `crates/virelai_ai/src/backend.rs`
- Create: `crates/virelai_ai/src/context.rs`
- Create: `crates/virelai_ai/src/validation.rs`
- Create: `crates/virelai_ai/src/generation.rs`

- [ ] **Step 1: Add virelai_ai crate and new dependencies to workspace**

Add to root `Cargo.toml`:
```toml
# [workspace] members -- add:
"crates/virelai_ai",

# [workspace.dependencies] -- add:
virelai_ai = { path = "crates/virelai_ai" }
reqwest = { version = "0.12", default-features = false, features = ["blocking", "json", "rustls-tls"] }
serde_json = "1"

# Root [dependencies] -- add:
virelai_ai = { workspace = true }
```

The full `[workspace]` members should be:
```toml
[workspace]
resolver = "2"
members = [
    "crates/virelai_core",
    "crates/virelai_render",
    "crates/virelai_input",
    "crates/virelai_anim",
    "crates/virelai_scene",
    "crates/virelai_audio",
    "crates/virelai_dialog",
    "crates/virelai_inventory",
    "crates/virelai_project",
    "crates/virelai_asset",
    "crates/virelai_ai",
]
```

- [ ] **Step 2: Create virelai_ai crate**

```toml
# crates/virelai_ai/Cargo.toml
[package]
name = "virelai_ai"
version.workspace = true
edition.workspace = true

[dependencies]
virelai_core.workspace = true
reqwest.workspace = true
serde.workspace = true
serde_json.workspace = true
log.workspace = true

[dev-dependencies]
pretty_assertions.workspace = true
```

```rust
// crates/virelai_ai/src/lib.rs
pub mod backend;
pub mod context;
pub mod validation;
pub mod generation;
```

Create empty stub files:
```rust
// crates/virelai_ai/src/backend.rs
// AIBackend trait, HttpBackend, AIRequest, AIError -- implemented in Task 7
```

```rust
// crates/virelai_ai/src/context.rs
// AIContext, DialogTurn, prompt building -- implemented in Task 5
```

```rust
// crates/virelai_ai/src/validation.rs
// validate_response() -- implemented in Task 6
```

```rust
// crates/virelai_ai/src/generation.rs
// generate_response() orchestrator -- implemented in Task 8
```

- [ ] **Step 3: Verify workspace compiles**

Run: `cargo check --workspace`
Expected: compiles (stub files contain only comments)

- [ ] **Step 4: Commit**

```bash
git add Cargo.toml crates/virelai_ai/
git commit -m "feat: scaffold virelai_ai crate with dependencies"
```

---

### Task 2: Extended Events (virelai_core)

**Files:**
- Modify: `crates/virelai_core/src/events.rs`

- [ ] **Step 1: Add AI event variants to EngineEvent**

In `crates/virelai_core/src/events.rs`, add two new variants to the `EngineEvent` enum after `AssetReloaded`:

```rust
// Add to EngineEvent enum:
/// AI dialog generation started for a node.
AIGenerationStarted { node_id: String },
/// AI dialog generation failed (timeout, constraint violation, network error).
AIGenerationFailed { node_id: String, reason: String },
```

The full enum should now be:
```rust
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
    AssetReloaded { path: String, asset_type: ReloadedAssetType },
    AIGenerationStarted { node_id: String },
    AIGenerationFailed { node_id: String, reason: String },
}
```

- [ ] **Step 2: Verify compilation**

Run: `cargo check --workspace`

- [ ] **Step 3: Commit**

```bash
git add crates/virelai_core/src/events.rs
git commit -m "feat: add AIGenerationStarted and AIGenerationFailed engine events"
```

---

### Task 3: Dialog System Extensions (virelai_dialog)

**Files:**
- Modify: `crates/virelai_dialog/src/dialog.rs`
- Modify: `crates/virelai_dialog/src/engine.rs`
- Modify: `crates/virelai_dialog/tests/dialog_test.rs`

This task has a **BREAKING CHANGE**: `DialogNode.text` changes from `String` to `Option<String>`. All downstream code that reads `node.text` must be updated (handled in Task 10).

- [ ] **Step 1: Add AIProfile struct to dialog.rs**

Add above the `DialogFile` struct:

```rust
/// Character AI profile for AI-powered dialog generation.
/// Defined in the dialog TOML file's [ai_profile] section.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct AIProfile {
    #[serde(default)]
    pub personality: String,
    #[serde(default)]
    pub speech_style: String,
    #[serde(default)]
    pub knowledge: Vec<String>,
    #[serde(default)]
    pub secrets: Vec<String>,
}
```

- [ ] **Step 2: Add Ai variant to NodeType**

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NodeType {
    Say,
    Choice,
    Ai,
}
```

- [ ] **Step 3: Extend DialogNode with AI fields**

Change `text` from `String` to `Option<String>` and add new fields:

```rust
#[derive(Debug, Clone, Deserialize)]
pub struct DialogNode {
    pub id: String,
    #[serde(rename = "type")]
    pub node_type: NodeType,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub choices: Vec<DialogChoice>,
    #[serde(default)]
    pub next: Option<String>,
    #[serde(default)]
    pub sets: Vec<String>,
    /// Fallback text when AI generation fails or is disabled.
    #[serde(default)]
    pub fallback: Option<String>,
    /// Constraints passed to the LLM in the system prompt.
    #[serde(default)]
    pub constraints: Option<String>,
    /// When false on an Ai node, AI is skipped and fallback is used. Default true.
    #[serde(default = "default_enabled")]
    pub enabled: bool,
}

fn default_enabled() -> bool { true }
```

- [ ] **Step 4: Add ai_profile field to DialogFile**

```rust
#[derive(Debug, Clone, Deserialize)]
pub struct DialogFile {
    pub meta: DialogMeta,
    #[serde(default)]
    pub ai_profile: Option<AIProfile>,
    pub nodes: Vec<DialogNode>,
}
```

- [ ] **Step 5: Update DialogState::advance() for Ai node type**

In `crates/virelai_dialog/src/engine.rs`, the `advance()` method's match on `node.node_type` needs to handle `NodeType::Ai`. An Ai node advances like a Say node (uses `node.next`):

```rust
let next_id = match node.node_type {
    NodeType::Say | NodeType::Ai => node.next.clone(),
    NodeType::Choice => node.choices.get(choice_index).map(|c| c.next.clone()),
};
```

- [ ] **Step 6: Add get_dialog_file() accessor to DialogEngine**

In `crates/virelai_dialog/src/engine.rs`, add a public method to `impl DialogEngine`:

```rust
pub fn get_dialog_file(&self, character_id: &str) -> Option<&DialogFile> {
    self.dialogs.get(character_id)
}
```

This is needed by the game loop (Task 10) to access `AIProfile` data for prompt building.

- [ ] **Step 7: Verify existing tests still pass**

Run: `cargo test -p virelai_dialog`

The existing dialog tests will break because they access `node.text` as `String`. Update them:

In `crates/virelai_dialog/tests/dialog_test.rs`, change assertions like:
```rust
// Before:
assert_eq!(greeting.text, "Welcome to the tavern, stranger!");
// After:
assert_eq!(greeting.text.as_deref(), Some("Welcome to the tavern, stranger!"));
```

Similarly for line 189:
```rust
// Before:
assert_eq!(node.unwrap().text, "Welcome to the tavern!");
// After:
assert_eq!(node.unwrap().text.as_deref(), Some("Welcome to the tavern!"));
```

Choice text fields (`DialogChoice.text`) remain `String` -- no change needed for those assertions (line 74).

- [ ] **Step 8: Write new tests for AI node parsing**

Add to `crates/virelai_dialog/tests/dialog_test.rs`:

```rust
#[test]
fn parse_ai_profile() {
    let toml = r#"
[meta]
character_id = "innkeeper"

[ai_profile]
personality = "Grizzled innkeeper"
speech_style = "Direct and plain"
knowledge = ["local legends", "ship routes"]
secrets = ["knows where treasure is"]

[[nodes]]
id = "greeting"
type = "say"
text = "Hello!"
"#;
    let file = DialogFile::from_toml(toml).unwrap();
    let profile = file.ai_profile.unwrap();
    assert_eq!(profile.personality, "Grizzled innkeeper");
    assert_eq!(profile.speech_style, "Direct and plain");
    assert_eq!(profile.knowledge, vec!["local legends", "ship routes"]);
    assert_eq!(profile.secrets, vec!["knows where treasure is"]);
}

#[test]
fn parse_without_ai_profile_backward_compat() {
    let toml = r#"
[meta]
character_id = "npc"

[[nodes]]
id = "greeting"
type = "say"
text = "Hello!"
"#;
    let file = DialogFile::from_toml(toml).unwrap();
    assert!(file.ai_profile.is_none());
}

#[test]
fn parse_ai_node_type() {
    let toml = r#"
[meta]
character_id = "innkeeper"

[[nodes]]
id = "ai_response"
type = "ai"
fallback = "The seas are rough."
constraints = "Keep under 100 words."
enabled = true
next = "greeting"

[[nodes]]
id = "greeting"
type = "say"
text = "Hello!"
"#;
    let file = DialogFile::from_toml(toml).unwrap();
    let ai_node = file.find_node("ai_response").unwrap();
    assert_eq!(ai_node.node_type, NodeType::Ai);
    assert!(ai_node.text.is_none());
    assert_eq!(ai_node.fallback.as_deref(), Some("The seas are rough."));
    assert_eq!(ai_node.constraints.as_deref(), Some("Keep under 100 words."));
    assert!(ai_node.enabled);
}

#[test]
fn ai_node_defaults() {
    let toml = r#"
[meta]
character_id = "innkeeper"

[[nodes]]
id = "ai_response"
type = "ai"
next = "end"

[[nodes]]
id = "end"
type = "say"
text = "Goodbye."
"#;
    let file = DialogFile::from_toml(toml).unwrap();
    let ai_node = file.find_node("ai_response").unwrap();
    assert_eq!(ai_node.node_type, NodeType::Ai);
    assert!(ai_node.text.is_none());
    assert!(ai_node.fallback.is_none());
    assert!(ai_node.constraints.is_none());
    assert!(ai_node.enabled); // default true
}
```

- [ ] **Step 9: Run tests**

Run: `cargo test -p virelai_dialog`
Expected: all tests pass

- [ ] **Step 10: Commit**

```bash
git add crates/virelai_dialog/
git commit -m "feat: extend dialog system with AIProfile, Ai node type, fallback/constraints/enabled fields"
```

---

### Task 4: AIConfig in ProjectConfig (virelai_project)

**Files:**
- Modify: `crates/virelai_project/src/config.rs`

- [ ] **Step 1: Add AIConfig struct**

Add to `crates/virelai_project/src/config.rs`:

```rust
/// AI dialog generation configuration.
#[derive(Debug, Clone, Deserialize)]
pub struct AIConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_base_url")]
    pub base_url: String,
    #[serde(default = "default_model")]
    pub model: String,
    #[serde(default = "default_api_key_env")]
    pub api_key_env: String,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u32,
    #[serde(default = "default_max_tokens")]
    pub max_tokens: u32,
}

fn default_base_url() -> String { "https://api.openai.com/v1".to_string() }
fn default_model() -> String { "gpt-4-turbo".to_string() }
fn default_api_key_env() -> String { "OPENAI_API_KEY".to_string() }
fn default_timeout_secs() -> u32 { 5 }
fn default_max_tokens() -> u32 { 200 }

impl Default for AIConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            base_url: default_base_url(),
            model: default_model(),
            api_key_env: default_api_key_env(),
            timeout_secs: default_timeout_secs(),
            max_tokens: default_max_tokens(),
        }
    }
}
```

- [ ] **Step 2: Add ai field to ProjectConfig**

```rust
pub struct ProjectConfig {
    #[serde(default)]
    pub project: ProjectInfo,
    #[serde(default)]
    pub display: DisplayConfig,
    #[serde(default)]
    pub audio: AudioConfig,
    #[serde(default)]
    pub paths: PathsConfig,
    #[serde(default)]
    pub menu_theme: MenuTheme,
    #[serde(default)]
    pub custom_settings: Vec<CustomSettingDef>,
    #[serde(default)]
    pub build: BuildConfig,
    #[serde(default)]
    pub ai: AIConfig,
}
```

- [ ] **Step 3: Verify existing project.toml files parse unchanged**

Run: `cargo test --workspace`
Expected: all existing tests pass (AIConfig defaults kick in for TOML files without `[ai]` section)

- [ ] **Step 4: Commit**

```bash
git add crates/virelai_project/src/config.rs
git commit -m "feat: add AIConfig to ProjectConfig with serde defaults"
```

---

### Task 5: AI Context & Prompt Building (TDD) -- virelai_ai

**Files:**
- Modify: `crates/virelai_ai/src/context.rs`
- Create: `crates/virelai_ai/tests/context_test.rs`

- [ ] **Step 1: Write tests first (TDD)**

Create `crates/virelai_ai/tests/context_test.rs`:

```rust
use virelai_ai::context::{AIContext, DialogTurn};

#[test]
fn system_prompt_includes_personality() {
    let ctx = AIContext {
        character_id: "innkeeper".to_string(),
        personality: "Grizzled innkeeper".to_string(),
        speech_style: "Direct and plain".to_string(),
        knowledge: vec!["local legends".to_string()],
        secrets: vec!["treasure location".to_string()],
        conversation_history: vec![],
        game_flags: std::collections::HashMap::new(),
        player_inventory: vec![],
        node_constraints: None,
    };
    let request = ctx.build_request(200);
    assert!(request.system_prompt.contains("innkeeper"));
    assert!(request.system_prompt.contains("Grizzled innkeeper"));
    assert!(request.system_prompt.contains("Direct and plain"));
}

#[test]
fn system_prompt_includes_knowledge() {
    let ctx = AIContext {
        character_id: "innkeeper".to_string(),
        personality: "Grizzled".to_string(),
        speech_style: "Plain".to_string(),
        knowledge: vec!["local legends".to_string(), "ship routes".to_string()],
        secrets: vec![],
        conversation_history: vec![],
        game_flags: std::collections::HashMap::new(),
        player_inventory: vec![],
        node_constraints: None,
    };
    let request = ctx.build_request(200);
    assert!(request.system_prompt.contains("local legends"));
    assert!(request.system_prompt.contains("ship routes"));
}

#[test]
fn system_prompt_includes_secrets_warning() {
    let ctx = AIContext {
        character_id: "innkeeper".to_string(),
        personality: "Grizzled".to_string(),
        speech_style: "Plain".to_string(),
        knowledge: vec![],
        secrets: vec!["treasure location".to_string()],
        conversation_history: vec![],
        game_flags: std::collections::HashMap::new(),
        player_inventory: vec![],
        node_constraints: None,
    };
    let request = ctx.build_request(200);
    assert!(request.system_prompt.contains("NEVER reveal"));
    assert!(request.system_prompt.contains("treasure location"));
}

#[test]
fn system_prompt_includes_constraints() {
    let ctx = AIContext {
        character_id: "innkeeper".to_string(),
        personality: "Grizzled".to_string(),
        speech_style: "Plain".to_string(),
        knowledge: vec![],
        secrets: vec![],
        conversation_history: vec![],
        game_flags: std::collections::HashMap::new(),
        player_inventory: vec![],
        node_constraints: Some("Keep under 100 words.".to_string()),
    };
    let request = ctx.build_request(200);
    assert!(request.system_prompt.contains("Keep under 100 words."));
}

#[test]
fn user_prompt_includes_conversation_history() {
    let ctx = AIContext {
        character_id: "innkeeper".to_string(),
        personality: "Grizzled".to_string(),
        speech_style: "Plain".to_string(),
        knowledge: vec![],
        secrets: vec![],
        conversation_history: vec![
            DialogTurn { speaker: "innkeeper".to_string(), text: "Welcome!".to_string() },
            DialogTurn { speaker: "player".to_string(), text: "Tell me about ships.".to_string() },
        ],
        game_flags: std::collections::HashMap::new(),
        player_inventory: vec![],
        node_constraints: None,
    };
    let request = ctx.build_request(200);
    assert!(request.user_prompt.contains("innkeeper: Welcome!"));
    assert!(request.user_prompt.contains("player: Tell me about ships."));
}

#[test]
fn user_prompt_includes_inventory_and_flags() {
    let mut flags = std::collections::HashMap::new();
    flags.insert("talked_about_ship".to_string(), true);
    flags.insert("has_coin".to_string(), true);
    flags.insert("unused_flag".to_string(), false);
    let ctx = AIContext {
        character_id: "innkeeper".to_string(),
        personality: "Grizzled".to_string(),
        speech_style: "Plain".to_string(),
        knowledge: vec![],
        secrets: vec![],
        conversation_history: vec![],
        game_flags: flags,
        player_inventory: vec!["rusty_key".to_string(), "oil_can".to_string()],
        node_constraints: None,
    };
    let request = ctx.build_request(200);
    assert!(request.user_prompt.contains("rusty_key"));
    assert!(request.user_prompt.contains("oil_can"));
    // Only true flags are included
    assert!(request.user_prompt.contains("talked_about_ship"));
    assert!(request.user_prompt.contains("has_coin"));
    assert!(!request.user_prompt.contains("unused_flag"));
}

#[test]
fn conversation_history_capped_at_20_turns() {
    let mut history = Vec::new();
    for i in 0..30 {
        history.push(DialogTurn {
            speaker: "npc".to_string(),
            text: format!("Line {}", i),
        });
    }
    let ctx = AIContext {
        character_id: "npc".to_string(),
        personality: "Test".to_string(),
        speech_style: "Test".to_string(),
        knowledge: vec![],
        secrets: vec![],
        conversation_history: history,
        game_flags: std::collections::HashMap::new(),
        player_inventory: vec![],
        node_constraints: None,
    };
    let request = ctx.build_request(200);
    // Should contain turns 10-29 (last 20), not turn 0-9
    assert!(!request.user_prompt.contains("Line 0"));
    assert!(!request.user_prompt.contains("Line 9"));
    assert!(request.user_prompt.contains("Line 10"));
    assert!(request.user_prompt.contains("Line 29"));
}

#[test]
fn build_request_sets_max_tokens() {
    let ctx = AIContext {
        character_id: "npc".to_string(),
        personality: "Test".to_string(),
        speech_style: "Test".to_string(),
        knowledge: vec![],
        secrets: vec![],
        conversation_history: vec![],
        game_flags: std::collections::HashMap::new(),
        player_inventory: vec![],
        node_constraints: None,
    };
    let request = ctx.build_request(150);
    assert_eq!(request.max_tokens, 150);
}
```

- [ ] **Step 2: Implement AIContext, DialogTurn, and build_request()**

Replace `crates/virelai_ai/src/context.rs`:

```rust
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
```

Note: `AIRequest` is defined here for now. It will be re-exported from `backend.rs` in Task 7. If there is a conflict, move the definition to `backend.rs` and import it here. The simplest approach: define `AIRequest` in `context.rs` and re-export from `backend.rs` via `pub use crate::context::AIRequest;`.

- [ ] **Step 3: Run tests**

Run: `cargo test -p virelai_ai`
Expected: all context tests pass

- [ ] **Step 4: Commit**

```bash
git add crates/virelai_ai/
git commit -m "feat: implement AIContext and prompt building with TDD"
```

---

### Task 6: Response Validation (TDD) -- virelai_ai

**Files:**
- Modify: `crates/virelai_ai/src/validation.rs`
- Create: `crates/virelai_ai/tests/validation_test.rs`

- [ ] **Step 1: Write tests first (TDD)**

Create `crates/virelai_ai/tests/validation_test.rs`:

```rust
use virelai_ai::validation::validate_response;

#[test]
fn clean_response_passes() {
    let secrets = vec!["treasure location".to_string()];
    let result = validate_response("The seas are rough these days.", &secrets);
    assert!(result.is_ok());
}

#[test]
fn empty_response_fails() {
    let secrets = vec![];
    let result = validate_response("", &secrets);
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("empty"));
}

#[test]
fn whitespace_only_response_fails() {
    let secrets = vec![];
    let result = validate_response("   \n\t  ", &secrets);
    assert!(result.is_err());
}

#[test]
fn secret_detected_fails() {
    let secrets = vec!["treasure location".to_string()];
    let result = validate_response("I know about the treasure location in the cave.", &secrets);
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("secret"));
}

#[test]
fn secret_detected_case_insensitive() {
    let secrets = vec!["Treasure Location".to_string()];
    let result = validate_response("the treasure location is hidden", &secrets);
    assert!(result.is_err());
}

#[test]
fn no_secrets_always_passes_content_check() {
    let secrets: Vec<String> = vec![];
    let result = validate_response("Any text here is fine.", &secrets);
    assert!(result.is_ok());
}
```

- [ ] **Step 2: Implement validate_response()**

Replace `crates/virelai_ai/src/validation.rs`:

```rust
/// Validate an AI-generated response against constraints.
///
/// Returns `Ok(())` if the response is valid, or `Err(reason)` if it fails.
///
/// Checks:
/// 1. Response is not empty/whitespace-only.
/// 2. Response does not contain any secret substrings (case-insensitive).
pub fn validate_response(response: &str, secrets: &[String]) -> Result<(), String> {
    // Empty/whitespace check
    if response.trim().is_empty() {
        return Err("empty response".to_string());
    }

    // Secrets filter (case-insensitive substring)
    let response_lower = response.to_lowercase();
    for secret in secrets {
        if response_lower.contains(&secret.to_lowercase()) {
            return Err(format!("secret leaked: response contains '{}'", secret));
        }
    }

    Ok(())
}
```

- [ ] **Step 3: Run tests**

Run: `cargo test -p virelai_ai`
Expected: all validation tests pass (plus context tests from Task 5)

- [ ] **Step 4: Commit**

```bash
git add crates/virelai_ai/
git commit -m "feat: implement response validation with secrets filter (TDD)"
```

---

### Task 7: AIBackend Trait & HttpBackend (TDD) -- virelai_ai

**Files:**
- Modify: `crates/virelai_ai/src/backend.rs`
- Create: `crates/virelai_ai/tests/backend_test.rs`

- [ ] **Step 1: Write tests first (TDD)**

Create `crates/virelai_ai/tests/backend_test.rs`:

```rust
use virelai_ai::backend::{HttpBackend, AIError};

#[test]
fn parse_valid_openai_response() {
    let json = r#"{
        "choices": [{
            "message": {
                "content": "Aye, the seas be rough."
            }
        }]
    }"#;
    let result = HttpBackend::parse_response(json);
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), "Aye, the seas be rough.");
}

#[test]
fn parse_error_response_missing_choices() {
    let json = r#"{"error": {"message": "Rate limit exceeded"}}"#;
    let result = HttpBackend::parse_response(json);
    assert!(result.is_err());
    match result.unwrap_err() {
        AIError::InvalidResponse(msg) => assert!(msg.contains("choices")),
        other => panic!("Expected InvalidResponse, got {:?}", other),
    }
}

#[test]
fn parse_empty_choices_array() {
    let json = r#"{"choices": []}"#;
    let result = HttpBackend::parse_response(json);
    assert!(result.is_err());
}

#[test]
fn build_request_body_format() {
    let body = HttpBackend::build_request_body(
        "gpt-4-turbo",
        "You are an innkeeper.",
        "Tell me about ships.",
        200,
    );
    let parsed: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(parsed["model"], "gpt-4-turbo");
    assert_eq!(parsed["max_tokens"], 200);
    assert_eq!(parsed["messages"][0]["role"], "system");
    assert_eq!(parsed["messages"][0]["content"], "You are an innkeeper.");
    assert_eq!(parsed["messages"][1]["role"], "user");
    assert_eq!(parsed["messages"][1]["content"], "Tell me about ships.");
}
```

- [ ] **Step 2: Implement AIBackend trait, AIError, and HttpBackend**

Replace `crates/virelai_ai/src/backend.rs`:

```rust
use crate::context::AIRequest;

/// Errors from AI generation.
#[derive(Debug)]
pub enum AIError {
    /// HTTP or network failure.
    NetworkError(String),
    /// Request timed out.
    Timeout,
    /// Response JSON could not be parsed or was malformed.
    InvalidResponse(String),
    /// Generated text violated a constraint (e.g., leaked a secret).
    ConstraintViolation(String),
    /// AI is disabled at the project or node level.
    Disabled,
}

impl std::fmt::Display for AIError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NetworkError(msg) => write!(f, "network error: {}", msg),
            Self::Timeout => write!(f, "request timed out"),
            Self::InvalidResponse(msg) => write!(f, "invalid response: {}", msg),
            Self::ConstraintViolation(msg) => write!(f, "constraint violation: {}", msg),
            Self::Disabled => write!(f, "AI is disabled"),
        }
    }
}

/// Trait for AI text generation backends.
/// Synchronous -- called from the AI worker thread.
pub trait AIBackend: Send {
    fn generate(&self, request: AIRequest) -> Result<String, AIError>;
}

/// HTTP backend targeting OpenAI-compatible chat completion APIs.
pub struct HttpBackend {
    base_url: String,
    api_key: Option<String>,
    model: String,
    client: reqwest::blocking::Client,
}

impl HttpBackend {
    pub fn new(base_url: String, api_key: Option<String>, model: String, timeout_secs: u32) -> Self {
        let client = reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(timeout_secs as u64))
            .build()
            .unwrap_or_default();
        Self { base_url, api_key, model, client }
    }

    /// Parse the OpenAI chat completion response JSON.
    /// Extracts `choices[0].message.content`.
    pub fn parse_response(body: &str) -> Result<String, AIError> {
        let json: serde_json::Value = serde_json::from_str(body)
            .map_err(|e| AIError::InvalidResponse(format!("JSON parse error: {}", e)))?;

        let content = json
            .get("choices")
            .and_then(|c| c.get(0))
            .and_then(|c| c.get("message"))
            .and_then(|m| m.get("content"))
            .and_then(|c| c.as_str())
            .ok_or_else(|| AIError::InvalidResponse("missing choices[0].message.content".to_string()))?;

        Ok(content.to_string())
    }

    /// Build the JSON request body for the OpenAI chat completion API.
    pub fn build_request_body(
        model: &str,
        system_prompt: &str,
        user_prompt: &str,
        max_tokens: u32,
    ) -> String {
        let body = serde_json::json!({
            "model": model,
            "messages": [
                {"role": "system", "content": system_prompt},
                {"role": "user", "content": user_prompt},
            ],
            "max_tokens": max_tokens,
        });
        body.to_string()
    }
}

impl AIBackend for HttpBackend {
    fn generate(&self, request: AIRequest) -> Result<String, AIError> {
        let body = Self::build_request_body(
            &self.model,
            &request.system_prompt,
            &request.user_prompt,
            request.max_tokens,
        );

        let mut http_request = self.client
            .post(format!("{}/chat/completions", self.base_url))
            .header("Content-Type", "application/json")
            .body(body);

        if let Some(ref key) = self.api_key {
            http_request = http_request.header("Authorization", format!("Bearer {}", key));
        }

        let response = http_request
            .send()
            .map_err(|e| {
                if e.is_timeout() {
                    AIError::Timeout
                } else {
                    AIError::NetworkError(e.to_string())
                }
            })?;

        let status = response.status();
        let response_body = response.text()
            .map_err(|e| AIError::NetworkError(format!("failed to read response: {}", e)))?;

        if !status.is_success() {
            return Err(AIError::NetworkError(format!(
                "HTTP {}: {}", status, response_body
            )));
        }

        Self::parse_response(&response_body)
    }
}
```

- [ ] **Step 3: Run tests**

Run: `cargo test -p virelai_ai`
Expected: all tests pass (context, validation, backend parsing/building)

Note: The `generate()` method itself is not unit-tested (requires live HTTP). It is tested manually and indirectly via the orchestrator.

- [ ] **Step 4: Commit**

```bash
git add crates/virelai_ai/
git commit -m "feat: implement AIBackend trait and HttpBackend with OpenAI-compatible API"
```

---

### Task 8: Generation Orchestrator -- virelai_ai

**Files:**
- Modify: `crates/virelai_ai/src/generation.rs`
- Modify: `crates/virelai_ai/src/lib.rs` (re-exports)

- [ ] **Step 1: Implement generate_response()**

Replace `crates/virelai_ai/src/generation.rs`:

```rust
use crate::backend::{AIBackend, AIError};
use crate::context::AIContext;
use crate::validation::validate_response;

/// Top-level AI generation: assembles context into a prompt, calls the backend,
/// validates the response, and returns the generated text.
pub fn generate_response(
    context: &AIContext,
    backend: &dyn AIBackend,
    max_tokens: u32,
) -> Result<String, AIError> {
    let request = context.build_request(max_tokens);
    let response_text = backend.generate(request)?;

    // Validate against secrets
    validate_response(&response_text, &context.secrets)
        .map_err(AIError::ConstraintViolation)?;

    Ok(response_text)
}
```

- [ ] **Step 2: Update lib.rs re-exports**

Replace `crates/virelai_ai/src/lib.rs`:

```rust
pub mod backend;
pub mod context;
pub mod validation;
pub mod generation;

// Re-export key types for convenience
pub use backend::{AIBackend, AIError, HttpBackend};
pub use context::{AIContext, AIRequest, DialogTurn};
pub use generation::generate_response;
pub use validation::validate_response;
```

- [ ] **Step 3: Verify compilation**

Run: `cargo check --workspace`

- [ ] **Step 4: Commit**

```bash
git add crates/virelai_ai/
git commit -m "feat: implement generate_response orchestrator and finalize virelai_ai public API"
```

---

### Task 9: Test Dialog File with AI Nodes

**Files:**
- Modify: `test_data/dialogs/innkeeper.toml`

- [ ] **Step 1: Add ai_profile and AI nodes to innkeeper.toml**

Replace `test_data/dialogs/innkeeper.toml` with:

```toml
[meta]
character_id = "innkeeper"
portrait = "innkeeper_portrait.png"

[ai_profile]
personality = "Grizzled innkeeper, seen much, speaks plainly"
speech_style = "Direct, occasional dialect, no flowery language"
knowledge = ["local legends", "ship routes", "supplies"]
secrets = ["knows where the treasure is hidden"]

[[nodes]]
id = "greeting"
type = "say"
text = "Welcome to the tavern, stranger!"
next = "greeting_choices"
sets = []

[[nodes]]
id = "greeting_choices"
type = "choice"
text = "What'll it be?"
choices = [
    { text = "Tell me about the ship", next = "ship_talk" },
    { text = "Ask about the locals", next = "locals_ai" },
    { text = "I need a room", next = "room_talk", requires = ["has_coin"] },
    { text = "Goodbye", next = "goodbye" },
]

[[nodes]]
id = "ship_talk"
type = "say"
text = "Aye, a fine vessel she was. Sailed all the way from the eastern isles before she ran aground."
next = "greeting_choices"
sets = ["talked_about_ship"]

[[nodes]]
id = "locals_ai"
type = "ai"
enabled = true
fallback = "The folk around here keep to themselves, mostly."
constraints = "Gossip about locals without being mean-spirited. Keep under 80 words."
next = "greeting_choices"

[[nodes]]
id = "room_talk"
type = "say"
text = "That'll be one coin. Up the stairs, second door on the left."
next = "goodbye"
sets = ["has_room"]

[[nodes]]
id = "goodbye"
type = "say"
text = "Safe travels!"
```

- [ ] **Step 2: Verify the file parses correctly**

This will be validated by the existing dialog loading in tests. Run:

```bash
cargo test -p virelai_dialog
```

Note: If the existing dialog_test.rs loads `innkeeper.toml` by path, verify those tests still pass with the updated file. The test assertions that checked `node.text` as `String` were already updated in Task 3 Step 6. The new `locals_ai` node has `text` as `None` which is fine since `text` is now `Option<String>`.

- [ ] **Step 3: Commit**

```bash
git add test_data/dialogs/innkeeper.toml
git commit -m "feat: add ai_profile and AI dialog node to innkeeper test data"
```

---

### Task 10: Integration -- AI Thread & Game Loop

**Files:**
- Modify: `src/main.rs`

This is the largest task. It wires up the AI crate with the game loop. The changes are broken into focused sections.

**BREAKING CHANGE handling:** `DialogNode.text` is now `Option<String>`. Every access to `node.text` in main.rs must be updated. The affected locations (identified by grep) are:

| Line | Current code | Updated code |
|------|-------------|--------------|
| ~759 | `text: node.text.clone()` | `text: node.text.clone().unwrap_or_default()` |
| ~775 | `&node.text` (TextBox::new for Say) | `node.text.as_deref().unwrap_or("")` |
| ~794 | `&node.text` (TextBox::with_choices) | `node.text.as_deref().unwrap_or("")` |

- [ ] **Step 1: Add new imports**

Add to the imports section at the top of `src/main.rs`:

```rust
use std::sync::mpsc;
use std::time::Instant;
use virelai_ai::{AIContext, DialogTurn, HttpBackend, generate_response};
use virelai_ai::backend::AIBackend;
use virelai_project::config::AIConfig;
```

- [ ] **Step 2: Add AI channel message types**

Add after the existing type/struct definitions (near `InteractionMode` or `VerbState`):

```rust
/// Request sent from the main thread to the AI worker thread.
struct AIGenerationRequest {
    node_id: String,
    context: AIContext,
    max_tokens: u32,
}

/// Response sent from the AI worker thread back to the main thread.
struct AIGenerationResponse {
    node_id: String,
    result: Result<String, virelai_ai::AIError>,
}
```

Add a helper method to `App` to prevent duplicate conversation history entries:

```rust
/// Push a dialog turn to conversation history, skipping if it duplicates the last entry.
fn push_conversation_turn(&mut self, speaker: String, text: String) {
    let dominated = matches!(self.conversation_history.last(), Some(last) if last.speaker == speaker && last.text == text);
    if !dominated {
        self.conversation_history.push(DialogTurn { speaker, text });
    }
}
```

**All conversation history pushes below use `self.push_conversation_turn()` instead of pushing directly.**

- [ ] **Step 3: Add new fields to App struct**

Add these fields to the `App` struct after the `dialog_state` field:

```rust
// AI dialog
ai_request_tx: Option<mpsc::Sender<AIGenerationRequest>>,
ai_response_rx: Option<mpsc::Receiver<AIGenerationResponse>>,
waiting_for_ai: bool,
ai_wait_start: Option<Instant>,
ai_timeout_secs: u32,
ai_max_tokens: u32,
ai_config_enabled: bool,
conversation_history: Vec<DialogTurn>,
```

Initialize them in `App::new()`:

```rust
ai_request_tx: None,
ai_response_rx: None,
waiting_for_ai: false,
ai_wait_start: None,
ai_timeout_secs: 5,
ai_max_tokens: 200,
ai_config_enabled: false,
conversation_history: Vec::new(),
```

- [ ] **Step 4: Set up AI worker thread on app init**

In the initialization section of `App` (where the project context is loaded and the renderer is set up), after loading project config, add AI thread setup:

```rust
// AI thread setup
if let Some(ref ctx) = project_ctx {
    let ai_cfg = &ctx.config().ai;
    app.ai_timeout_secs = ai_cfg.timeout_secs;
    app.ai_max_tokens = ai_cfg.max_tokens;
    app.ai_config_enabled = ai_cfg.enabled;

    if ai_cfg.enabled {
        let api_key = std::env::var(&ai_cfg.api_key_env).ok();
        if api_key.is_none() {
            log::warn!(
                "AI enabled but env var '{}' not set -- AI nodes will use fallback text",
                ai_cfg.api_key_env
            );
            app.ai_config_enabled = false;
        } else {
            let base_url = ai_cfg.base_url.clone();
            let model = ai_cfg.model.clone();
            let timeout_secs = ai_cfg.timeout_secs;

            let (req_tx, req_rx) = mpsc::channel::<AIGenerationRequest>();
            let (resp_tx, resp_rx) = mpsc::channel::<AIGenerationResponse>();

            app.ai_request_tx = Some(req_tx);
            app.ai_response_rx = Some(resp_rx);

            std::thread::spawn(move || {
                let backend = HttpBackend::new(base_url, api_key, model, timeout_secs);
                while let Ok(request) = req_rx.recv() {
                    let result = generate_response(
                        &request.context,
                        &backend,
                        request.max_tokens,
                    );
                    let _ = resp_tx.send(AIGenerationResponse {
                        node_id: request.node_id,
                        result,
                    });
                }
                log::info!("AI worker thread exiting");
            });

            log::info!("AI dialog worker thread started");
        }
    }
}
```

Note: The exact location depends on where App initialization happens. Look for where `project_ctx` is available and `App` fields are being set. This may be in the `resumed()` handler or in `App::new()` depending on when project context is loaded.

- [ ] **Step 5: Fix DialogNode.text accesses (breaking change)**

Update the three locations in `update_dialog_text_box()`:

Location 1 (~line 759): DialogNodeReached event emission
```rust
// Before:
text: node.text.clone(),
// After:
text: node.text.clone().unwrap_or_default(),
```

Location 2 (~line 775): TextBox::new for Say nodes
```rust
// Before:
&node.text,
// After:
node.text.as_deref().unwrap_or(""),
```

Location 3 (~line 794): TextBox::with_choices for Choice nodes
```rust
// Before:
&node.text,
// After:
node.text.as_deref().unwrap_or(""),
```

- [ ] **Step 6: Handle Ai nodes in update_dialog_text_box()**

**Borrow checker note:** The pattern `self.send_ai_request(&node)` where `node` came from `self.dialog_engine.get_node()` creates conflicting borrows -- an immutable borrow of `self` (via the node reference) and a mutable borrow of `self` (via `send_ai_request(&mut self)`). The fix: extract needed data from the node into local variables BEFORE calling `send_ai_request`, and change `send_ai_request` to take those individual fields instead of `&DialogNode`:

```rust
// Extract data before mutable borrow
let node_id = node.id.clone();
let node_constraints = node.constraints.clone();
let node_fallback = node.fallback.clone();
let ai_profile_data = self.dialog_engine.get_dialog_file(&state_char_id)
    .and_then(|f| f.ai_profile.as_ref())
    .cloned();
// Now safe to call mutable method
self.send_ai_request(node_id, node_constraints, ai_profile_data);
```

In the `match node.node_type` block inside `update_dialog_text_box()`, add handling for `NodeType::Ai`:

```rust
NodeType::Ai => {
    // AI node: check if we should generate or use fallback
    if self.ai_config_enabled && node.enabled {
        // Trigger AI generation -- handled in the frame update loop
        // For now, show "thinking" placeholder
        if !self.waiting_for_ai {
            // Extract node data before mutable borrow (see borrow checker note above)
            let node_id = node.id.clone();
            let node_constraints = node.constraints.clone();
            let node_fallback = node.fallback.clone();
            self.send_ai_request(node_id, node_constraints);
        }
        // Display thinking animation
        let tb = TextBox::new(
            Rect::new(140.0, 480.0, 1000.0, 140.0),
            "...",
            FONT_SCALE,
        );
        self.active_text_box = Some(tb);
    } else {
        // AI disabled or node disabled -- use fallback
        let text = node.fallback.as_deref().unwrap_or("...");
        // Track in conversation history (dedup guard)
        self.push_conversation_turn(node.id.clone(), text.to_string());
        let tb = TextBox::new(
            Rect::new(140.0, 480.0, 1000.0, 140.0),
            text,
            FONT_SCALE,
        );
        self.active_text_box = Some(tb);
    }
}
```

- [ ] **Step 7: Implement send_ai_request() helper**

Add a new method to `App`:

```rust
/// Takes individual fields instead of &DialogNode to avoid borrow checker conflicts.
/// The caller extracts node data into locals before calling this mutable method.
fn send_ai_request(&mut self, node_id: String, node_constraints: Option<String>) {
    let character_id = match &self.dialog_state {
        Some(s) => s.character_id.clone(),
        None => return,
    };

    // Get AI profile from the dialog file
    let dialog_file = self.dialog_engine.get_dialog_file(&character_id);
    let (personality, speech_style, knowledge, secrets) = match dialog_file {
        Some(file) => match &file.ai_profile {
            Some(profile) => (
                profile.personality.clone(),
                profile.speech_style.clone(),
                profile.knowledge.clone(),
                profile.secrets.clone(),
            ),
            None => (String::new(), String::new(), vec![], vec![]),
        },
        None => (String::new(), String::new(), vec![], vec![]),
    };

    let context = AIContext {
        character_id,
        personality,
        speech_style,
        knowledge,
        secrets,
        conversation_history: self.conversation_history.clone(),
        game_flags: self.flags.all_flags().clone(),
        player_inventory: self.inventory.items().to_vec(),
        node_constraints,
    };

    if let Some(ref tx) = self.ai_request_tx {
        let _ = tx.send(AIGenerationRequest {
            node_id: node_id.clone(),
            context,
            max_tokens: self.ai_max_tokens,
        });
        self.waiting_for_ai = true;
        self.ai_wait_start = Some(Instant::now());
        self.event_bus.emit(EngineEvent::AIGenerationStarted {
            node_id,
        });
    }
}
```

**Note:** This method calls `self.dialog_engine.get_dialog_file(&character_id)` which was added in Task 3 Step 6.

- [ ] **Step 8: Poll AI responses in the frame update loop**

In the main update/input handling section, when `self.mode == InteractionMode::Dialog` and `self.waiting_for_ai == true`, add polling logic. This goes BEFORE the existing click handling:

```rust
// Poll AI response
if self.waiting_for_ai {
    // Check for timeout
    if let Some(start) = self.ai_wait_start {
        if start.elapsed().as_secs() >= self.ai_timeout_secs as u64 {
            log::warn!("AI generation timed out");
            self.handle_ai_failure("timeout");
        }
    }

    // Check for response (non-blocking)
    if let Some(ref rx) = self.ai_response_rx {
        if let Ok(response) = rx.try_recv() {
            match response.result {
                Ok(text) => {
                    self.handle_ai_success(&text);
                }
                Err(err) => {
                    log::warn!("AI generation failed: {}", err);
                    self.handle_ai_failure(&err.to_string());
                }
            }
        }
    }

    // Update thinking animation (cycle dots)
    if self.waiting_for_ai {
        if let Some(start) = self.ai_wait_start {
            let elapsed = start.elapsed().as_millis();
            let dots = match (elapsed / 500) % 3 {
                0 => ".",
                1 => "..",
                _ => "...",
            };
            let tb = TextBox::new(
                Rect::new(140.0, 480.0, 1000.0, 140.0),
                dots,
                FONT_SCALE,
            );
            self.active_text_box = Some(tb);
        }
    }
}
```

- [ ] **Step 9: Implement handle_ai_success() and handle_ai_failure()**

```rust
fn handle_ai_success(&mut self, text: &str) {
    self.waiting_for_ai = false;
    self.ai_wait_start = None;

    // Add to conversation history (dedup guard)
    if let Some(ref state) = self.dialog_state {
        self.push_conversation_turn(state.character_id.clone(), text.to_string());
    }

    // Display the generated text
    let tb = TextBox::new(
        Rect::new(140.0, 480.0, 1000.0, 140.0),
        text,
        FONT_SCALE,
    );
    self.active_text_box = Some(tb);

    // Emit DialogNodeReached with the generated text
    if let Some(ref state) = self.dialog_state {
        self.event_bus.emit(EngineEvent::DialogNodeReached {
            node_id: state.current_node_id.clone(),
            text: text.to_string(),
        });
    }
}

fn handle_ai_failure(&mut self, reason: &str) {
    self.waiting_for_ai = false;
    self.ai_wait_start = None;

    // Get fallback text from the current node
    let fallback = self.dialog_state.as_ref().and_then(|state| {
        self.dialog_engine
            .get_node(&state.character_id, &state.current_node_id)
            .and_then(|node| node.fallback.clone())
    });
    let text = fallback.as_deref().unwrap_or("...");

    // Add to conversation history (dedup guard)
    if let Some(ref state) = self.dialog_state {
        self.push_conversation_turn(state.character_id.clone(), text.to_string());

        self.event_bus.emit(EngineEvent::AIGenerationFailed {
            node_id: state.current_node_id.clone(),
            reason: reason.to_string(),
        });
    }

    // Display fallback
    let tb = TextBox::new(
        Rect::new(140.0, 480.0, 1000.0, 140.0),
        text,
        FONT_SCALE,
    );
    self.active_text_box = Some(tb);
}
```

- [ ] **Step 10: Block clicks while waiting for AI**

In the `InteractionMode::Dialog` input handling, guard against clicks while waiting:

```rust
InteractionMode::Dialog => {
    // (AI polling logic from Step 8 goes here, before click handling)

    if self.input.is_mouse_pressed(MouseButton::Left) && !self.waiting_for_ai {
        self.handle_dialog_click(screen_mouse);
    }
}
```

- [ ] **Step 11: Handle Ai node type in handle_dialog_click()**

In `handle_dialog_click()`, the match on `node_type` needs a case for `Ai`. An Ai node advances like a Say node on click (after the AI text has been displayed):

```rust
Some(NodeType::Say) | Some(NodeType::Ai) => {
    // Click to advance
    if let Some(ds) = &mut self.dialog_state {
        ds.advance(0, &self.dialog_engine);
    }
    self.update_dialog_text_box();
}
```

- [ ] **Step 12: Track conversation history for Say and Choice nodes**

In `update_dialog_text_box()`, add conversation history tracking for Say nodes:

```rust
NodeType::Say => {
    let text = node.text.as_deref().unwrap_or("");
    // Track in conversation history (dedup guard)
    if let Some(ref state) = self.dialog_state {
        self.push_conversation_turn(state.character_id.clone(), text.to_string());
    }
    let tb = TextBox::new(
        Rect::new(140.0, 480.0, 1000.0, 140.0),
        text,
        FONT_SCALE,
    );
    self.active_text_box = Some(tb);
}
```

For Choice nodes, track the selected choice text in `handle_dialog_click()` before advancing:

```rust
Some(NodeType::Choice) => {
    if let Some(tb) = &self.active_text_box {
        if let Some(display_idx) = tb.choice_at_click(screen_pos) {
            let char_id = state.character_id.clone();
            let node_id = state.current_node_id.clone();
            let node = self.dialog_engine.get_node(&char_id, &node_id);
            if let Some(node) = node {
                let available = self.dialog_engine.available_choices(node, &self.flags);
                if let Some(&(original_idx, ref choice)) = available.get(display_idx) {
                    // Track player choice in conversation history (dedup guard)
                    self.push_conversation_turn("player".to_string(), choice.text.clone());
                    self.event_bus.emit(EngineEvent::DialogChoiceSelected {
                        choice_index: original_idx,
                    });
                    if let Some(ds) = &mut self.dialog_state {
                        ds.advance(original_idx, &self.dialog_engine);
                    }
                    self.update_dialog_text_box();
                }
            }
        }
    }
}
```

- [ ] **Step 13: Clear conversation history on dialog end**

In `update_dialog_text_box()`, where `state.finished` is detected and dialog ends, add:

```rust
if state.finished {
    self.event_bus.emit(EngineEvent::DialogEnded {
        character_id: state.character_id.clone(),
    });
    self.dialog_state = None;
    self.active_text_box = None;
    self.conversation_history.clear();
    self.mode = InteractionMode::Explore;
    return;
}
```

- [ ] **Step 14: Verify compilation**

Run: `cargo check --workspace`

Fix any remaining compilation errors. Common issues:
- Missing imports
- Borrow checker complaints (clone where needed)
- The `available.get(display_idx)` destructuring may need adjustment depending on exact types

- [ ] **Step 15: Commit**

```bash
git add src/main.rs
git commit -m "feat: integrate AI dialog thread with game loop, conversation history, and thinking animation"
```

---

### Task 11: AI Node Handling in DialogState

**Files:**
- Verify: `crates/virelai_dialog/src/engine.rs`

This task is mostly verification. The dialog engine's `advance()` method was updated in Task 3 Step 5 to handle `NodeType::Ai` the same as `NodeType::Say`. The game loop handles the AI-specific behavior (generation, waiting, fallback) before calling `advance()`.

- [ ] **Step 1: Verify advance() handles Ai nodes**

Confirm that `DialogState::advance()` in `crates/virelai_dialog/src/engine.rs` has:

```rust
let next_id = match node.node_type {
    NodeType::Say | NodeType::Ai => node.next.clone(),
    NodeType::Choice => node.choices.get(choice_index).map(|c| c.next.clone()),
};
```

- [ ] **Step 2: Write a test for Ai node advancement**

Add to `crates/virelai_dialog/tests/dialog_test.rs`:

```rust
#[test]
fn ai_node_advances_to_next() {
    let toml = r#"
[meta]
character_id = "npc"

[[nodes]]
id = "start"
type = "ai"
fallback = "Hello."
next = "end"

[[nodes]]
id = "end"
type = "say"
text = "Goodbye."
"#;
    let mut engine = DialogEngine::new();
    engine.load_from_toml(toml).unwrap();
    let mut state = engine.start_dialog("npc", "start").unwrap();

    assert_eq!(state.current_node_id, "start");
    assert!(!state.finished);

    state.advance(0, &engine);
    assert_eq!(state.current_node_id, "end");
    assert!(!state.finished);

    state.advance(0, &engine);
    assert!(state.finished);
}
```

- [ ] **Step 3: Run tests**

Run: `cargo test -p virelai_dialog`

- [ ] **Step 4: Commit**

```bash
git add crates/virelai_dialog/
git commit -m "test: verify AI node advancement in DialogState"
```

---

### Task 12: Final Verification

- [ ] **Step 1: Run all workspace tests**

```bash
cargo test --workspace
```

Expected: all tests pass. Fix any failures.

- [ ] **Step 2: Run clippy**

```bash
cargo clippy --workspace -- -D warnings
```

Fix any warnings. Common issues:
- Unused imports from the AI integration
- Needless clones that clippy catches
- Missing `#[allow(dead_code)]` on types only used in certain configurations

- [ ] **Step 3: Verify cargo check**

```bash
cargo check --workspace
```

- [ ] **Step 4: Manual testing checklist**

The following tests require a running AI backend (llama.cpp server, Ollama, or OpenAI API key):

- [ ] Configure `project.toml` with `[ai]` section pointing to a local or remote API
- [ ] Talk to innkeeper NPC -- AI nodes generate responses
- [ ] Set `[ai] enabled = false` -- all AI nodes use fallback text
- [ ] Set individual node `enabled = false` -- that node uses fallback, others still try AI
- [ ] Kill the AI server mid-conversation -- timeout fires, fallback text used
- [ ] Verify thinking animation shows cycling dots while waiting
- [ ] Verify conversation history persists across multiple exchanges within one dialog
- [ ] Verify conversation history clears when dialog ends
- [ ] Verify secrets are not revealed in generated responses (test with a prompt likely to trigger it)

- [ ] **Step 5: Commit**

```bash
git add -A
git commit -m "chore: final verification and cleanup for Phase 6 AI dialog"
```

---

## Dependency Graph

```
Task 1  (crate setup)
  |
  +---> Task 2  (events)
  |       |
  +---> Task 3  (dialog extensions) --+
  |       |                           |
  +---> Task 4  (project config)      |
  |       |                           |
  +---> Task 5  (context/prompt) -----+---> Task 10 (integration)
  |       |                           |        |
  +---> Task 6  (validation) ---------+        +---> Task 12 (verification)
  |       |                           |
  +---> Task 7  (backend) -----------+
          |
          +---> Task 8  (orchestrator) ---+
                                          |
Task 9  (test data) ---------------------+
Task 11 (dialog state verify) ----------+
```

Tasks 2, 3, 4 can run in parallel after Task 1.
Tasks 5, 6, 7 can run in parallel after Task 1.
Task 8 depends on Tasks 5, 6, 7.
Task 9 depends on Task 3.
Task 10 depends on Tasks 2, 3, 4, 8.
Task 11 depends on Task 3.
Task 12 depends on all previous tasks.
