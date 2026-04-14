# Phase 6: AI Dialog — Design Specification

**Date:** 2026-04-12
**Status:** Draft
**Depends on:** Phase 4 (Adventure Game Systems)

## Overview

Phase 6 adds AI-powered dialog generation to the existing dialog system. A new `virelai_ai` crate provides an HTTP-based backend (OpenAI-compatible API format), context assembly from game state, response validation, and fallback to scripted text on failure. Dialog nodes can be individually marked for AI generation while mixing seamlessly with authored content.

**Milestone:** AI dialog nodes generate responses via HTTP API backend (covers OpenAI, Anthropic, llama.cpp server, Ollama). Character AI profiles define personality and constraints. Validation checks generated responses against constraints and secrets. Fallback to scripted text on failure/timeout. Per-node enable/disable.

**Distribution model:** AI backends are external services (cloud APIs or local servers). No models are embedded in the engine binary in Phase 6. The architecture supports future embedded model integration via the `AIBackend` trait.

**Future:** Embedded model support (in-process via FFI) is planned for a later phase. TTS with per-character voice profiles is planned for Phase 10.

---

## 1. virelai_ai Crate Structure

**New crate** with four modules:

- `backend.rs` — `AIBackend` trait + `HttpBackend` implementation
- `context.rs` — `AIContext` assembly, `AIProfile` type, prompt building
- `validation.rs` — constraint and secrets checking on generated responses
- `generation.rs` — top-level `generate_response()` that orchestrates context → backend → validation

**Dependencies:** `virelai_core` (for FlagStore), `reqwest` (blocking HTTP client — brings its own tokio internally), `serde`, `serde_json`, `log`.

**Does NOT depend on** `virelai_dialog`. The dialog crate's types get extended with AI fields, but the AI crate receives data via `AIContext` — no direct type coupling. Dependency graph: `virelai_dialog → virelai_core`, `virelai_ai → virelai_core`, binary → both.

### Crate Cargo.toml

```toml
[dependencies]
virelai_core.workspace = true
reqwest = { version = "0.12", features = ["blocking", "json"] }
serde.workspace = true
serde_json = "1"
log.workspace = true
```

---

## 2. Dialog System Extensions

### Extended DialogNode Fields

All backward-compatible via `#[serde(default)]`:

- `text` field changes from `String` to `Option<String>` with `#[serde(default)]`. For `Say` and `Choice` nodes, `text` is expected (missing text renders as empty string). For `Ai` nodes, `text` is unused (the response comes from generation).
- `fallback: Option<String>` — text displayed if AI generation fails/times out. For `Ai` nodes, if fallback is `None` and AI fails, the engine displays "..." as a placeholder.
- `constraints: Option<String>` — guardrails for the LLM (e.g., "Keep under 100 words. Don't reveal the treasure location.")
- `enabled: bool` — default `true`. When `false` on an `Ai` node, AI is skipped and `fallback` is used immediately. Allows toggling without removing the node.

**Removed:** The `ai: bool` field is NOT needed. AI behavior is determined solely by `node_type == Ai`. The `enabled` field handles the "skip AI" case.

### New NodeType Variant

Add `Ai` to the existing enum:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NodeType {
    Say,
    Choice,
    Ai,
}
```

An `Ai` node behaves like a `Say` node (displays text, advances to `next`) but the text comes from generation instead of the `text` field. The game loop checks `node_type == Ai && enabled == true` to trigger AI generation.

### AIProfile

Defined in `virelai_dialog` (where it is deserialized from TOML). The `virelai_ai` crate does NOT reference this type directly — instead, the game loop extracts the profile data and passes it into `AIContext` as plain fields (personality string, speech_style string, knowledge vec, secrets vec). This avoids `virelai_ai` depending on `virelai_dialog`.

New optional section in dialog TOML files:

```toml
[ai_profile]
personality = "Grizzled innkeeper, seen much, speaks plainly"
speech_style = "Direct, occasional dialect, no flowery language"
knowledge = ["local legends", "ship routes", "supplies"]
secrets = ["knows where the treasure is hidden"]
```

**Type:**

```
struct AIProfile {
    personality: String,
    speech_style: String,
    knowledge: Vec<String>,
    secrets: Vec<String>,
}
```

Added to `DialogFile` as `ai_profile: Option<AIProfile>`. `#[serde(default)]` — existing dialog files without this section parse unchanged.

### Extended TOML Example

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

[[nodes]]
id = "greeting_choices"
type = "choice"
text = "What'll it be?"
choices = [
    { text = "Ask about ships", next = "ship_ai" },
    { text = "Ask about locals", next = "locals_ai" },
    { text = "Goodbye", next = "goodbye" },
]

[[nodes]]
id = "ship_ai"
type = "ai"
enabled = true
fallback = "Aye, the seas are treacherous these days."
constraints = "Keep answer under 100 words. Do not reveal exact ship coordinates. Stay in character."
next = "greeting_choices"

[[nodes]]
id = "locals_ai"
type = "ai"
enabled = true
fallback = "The folk around here keep to themselves, mostly."
constraints = "Gossip about locals without being mean-spirited. Do not mention the guard captain's secret."
next = "greeting_choices"

[[nodes]]
id = "goodbye"
type = "say"
text = "Safe travels!"
```

---

## 3. AI Backend

### AIBackend Trait

```rust
pub trait AIBackend: Send {
    fn generate(&self, request: AIRequest) -> Result<String, AIError>;
}
```

Synchronous from the caller's perspective. The background AI thread calls it. `Send` required because it lives on the worker thread.

### HttpBackend

Single implementation covering all OpenAI-compatible APIs:

```
HttpBackend {
    base_url: String,          // "https://api.openai.com/v1" or "http://localhost:8080/v1"
    api_key: Option<String>,   // None for local servers that don't require auth
    model: String,             // "gpt-4-turbo", "claude-3-5-sonnet", etc.
    client: reqwest::blocking::Client,
}
```

POSTs to `{base_url}/chat/completions` with standard OpenAI chat format:

```json
{
  "model": "gpt-4-turbo",
  "messages": [
    {"role": "system", "content": "...character profile + constraints..."},
    {"role": "user", "content": "...context + prompt..."}
  ],
  "max_tokens": 200
}
```

Parses the response's `choices[0].message.content` field.

**Compatible with:** OpenAI, Anthropic (OpenAI-compatible endpoint), llama.cpp server (`--api-key` optional), Ollama, LM Studio, vLLM, and any provider speaking the OpenAI chat format.

### AIRequest

```
struct AIRequest {
    system_prompt: String,
    user_prompt: String,
    max_tokens: u32,
}
```

### AIError

```
enum AIError {
    NetworkError(String),
    Timeout,
    InvalidResponse(String),
    ConstraintViolation(String),
    Disabled,
}
```

### Configuration (project.toml)

```toml
[ai]
enabled = true
base_url = "https://api.openai.com/v1"
model = "gpt-4-turbo"
api_key_env = "OPENAI_API_KEY"
timeout_secs = 5
max_tokens = 200
```

- `enabled` — master switch for AI generation. Default `false`.
- `base_url` — API endpoint. Default `"https://api.openai.com/v1"`.
- `model` — model identifier. Default `"gpt-4-turbo"`.
- `api_key_env` — name of environment variable containing the API key. The key is NOT stored in the config file. If the env var is unset and the backend requires auth, AI is disabled with a warning.
- `timeout_secs` — seconds before falling back to scripted text. Default `5`.
- `max_tokens` — maximum response length. Default `200`.

### AIConfig Type (in virelai_project)

Added to `ProjectConfig`:

```
struct AIConfig {
    enabled: bool,          // default false
    base_url: String,       // default "https://api.openai.com/v1"
    model: String,          // default "gpt-4-turbo"
    api_key_env: String,    // default "OPENAI_API_KEY"
    timeout_secs: u32,      // default 5
    max_tokens: u32,        // default 200
}
```

All fields have serde defaults. The `[ai]` section in project.toml is entirely optional.

---

## 4. Context Assembly & Prompt Building

### AIContext

Assembled by the game loop from current state, passed to the AI crate:

```
struct AIContext {
    character_id: String,
    personality: String,
    speech_style: String,
    knowledge: Vec<String>,
    secrets: Vec<String>,
    conversation_history: Vec<DialogTurn>,
    game_flags: HashMap<String, bool>,
    player_inventory: Vec<String>,
    node_constraints: Option<String>,
}
```

The game loop populates `AIContext` from `DialogFile.ai_profile` fields and game state. `game_flags` is populated via `FlagStore::all_flags().clone()` (the `all_flags()` method was added in Phase 5 and returns `&HashMap<String, bool>`).
```

### DialogTurn

A single exchange in the conversation:

```
struct DialogTurn {
    speaker: String,    // character_id or "player"
    text: String,
}
```

The game loop tracks conversation history — each displayed dialog node (Say, Choice selection, AI response) appends a `DialogTurn`. History is cleared when a dialog ends. When building the prompt, only the last 20 turns are included to avoid exceeding token limits. This cap is hardcoded for Phase 6 — a configurable token budget can be added later.

### Prompt Building

`AIContext` provides `build_request(max_tokens) -> AIRequest`.

**System prompt** assembled from profile:

```
You are roleplaying as {character_id}.
Personality: {profile.personality}
Speech style: {profile.speech_style}
You know about: {knowledge, comma-joined}
NEVER reveal these secrets: {secrets, comma-joined}
{node_constraints, if present}
Respond in character. Keep your response concise.
```

**User prompt** assembled from history and game state:

```
[Conversation so far]
{speaker}: {text}
{speaker}: {text}
...

[Game context]
The player has: {inventory items, comma-joined}
Story state: {relevant flags that are true, comma-joined}

Continue the conversation in character.
```

### Response Validation

After the LLM responds, two checks:

1. **Secrets filter:** Does the response contain any substring from `profile.secrets`? Case-insensitive check. If violated → `Err(AIError::ConstraintViolation)`, fallback text is used.

2. **Empty/whitespace check:** Is the response empty or whitespace-only? If so → `Err(AIError::InvalidResponse)`, fallback text is used.

No sophisticated quality scoring in Phase 6. The constraints in the system prompt do most of the work. The secrets filter is the safety net.

---

## 5. Game Loop Integration

### Threading Model

On startup, the game loop spawns one AI worker thread. Communication via `std::sync::mpsc` channels:

```
main thread  --[AIGenerationRequest]--> AI thread
AI thread    --[AIGenerationResponse]--> main thread
```

```
struct AIGenerationRequest {
    node_id: String,
    context: AIContext,
    max_tokens: u32,
}

struct AIGenerationResponse {
    node_id: String,
    result: Result<String, AIError>,
}
```

The AI thread blocks on the receive channel. When it gets a request, it calls `backend.generate()`, runs validation, sends the response back. One request at a time.

### Game Loop Flow (AI Node)

1. `DialogEngine.get_node()` returns a node with `node_type == Ai` and `enabled == true`
2. Check if AI is configured (`[ai] enabled = true` in project.toml, backend API key available)
3. If AI disabled/unconfigured → use `fallback` text immediately, behave as Say node
4. Assemble `AIContext` from current game state (flags, inventory, conversation history, character profile)
5. Send `AIGenerationRequest` to AI thread via channel
6. Set `waiting_for_ai = true` on the Dialog mode state
7. Emit `AIGenerationStarted { node_id }` event
8. Display "thinking" animation (cycling dots in TextBox, e.g., "..." → "...." → ".....")
9. Each frame: `try_recv()` on response channel (non-blocking)
   - Also check elapsed time against `timeout_secs`
10. On response received:
    - `Ok(text)` → display in dialog TextBox, append to conversation history
    - `Err(ConstraintViolation(_))` → log warning, use `fallback`, emit `AIGenerationFailed`
    - `Err(_)` → log warning, use `fallback`, emit `AIGenerationFailed`
11. On timeout exceeded → log warning, use `fallback`, emit `AIGenerationFailed { node_id, reason: "timeout" }`
12. Set `waiting_for_ai = false`
13. `DialogState::advance()` proceeds identically to scripted nodes

### No New InteractionMode Variant

The `Dialog` mode gains a `waiting_for_ai: bool` field. While waiting, clicks are ignored. No new enum variant needed.

### New App Fields

```
ai_backend: Option<Box<dyn AIBackend>>,
ai_request_tx: Option<mpsc::Sender<AIGenerationRequest>>,
ai_response_rx: Option<mpsc::Receiver<AIGenerationResponse>>,
waiting_for_ai: bool,
ai_wait_start: Option<Instant>,
ai_timeout_secs: u32,
conversation_history: Vec<DialogTurn>,
```

### Extended Events

New variants added to `EngineEvent`:

```
AIGenerationStarted { node_id: String },
AIGenerationFailed { node_id: String, reason: String },
```

No success event needed — `DialogNodeReached` already fires with the text regardless of source.

---

## 6. Enable/Disable Granularity

AI can be disabled at multiple levels:

1. **Project level:** `[ai] enabled = false` in project.toml → all AI disabled
2. **Per-node:** `enabled = false` on a dialog node → that specific node uses fallback
3. **Runtime:** If API key env var is unset → AI disabled with warning, all nodes use fallback
4. **Timeout:** If a specific generation times out → that node uses fallback, other nodes still try

Per-scene and per-character granularity deferred to a future phase. For Phase 6, the project-level toggle and per-node toggle are sufficient.

---

## 7. New Crate Dependencies

```toml
# Workspace root Cargo.toml additions:
virelai_ai = { path = "crates/virelai_ai" }
reqwest = { version = "0.12", default-features = false, features = ["blocking", "json", "rustls-tls"] }
serde_json = "1"

# crates/virelai_ai/Cargo.toml
[dependencies]
virelai_core.workspace = true
reqwest.workspace = true
serde.workspace = true
serde_json.workspace = true
log.workspace = true
```

The root binary adds `virelai_ai` to its dependencies.

`virelai_project` gets an `AIConfig` added to `ProjectConfig` with `#[serde(default)]`.

---

## 8. File Structure

```
crates/
  virelai_ai/
    Cargo.toml
    src/
      lib.rs            # Re-exports
      backend.rs        # AIBackend trait, HttpBackend, AIRequest, AIError
      context.rs        # AIContext, DialogTurn, prompt building
      validation.rs     # validate_response() — secrets filter, empty check
      generation.rs     # generate_response() — orchestrates context → backend → validation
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

## 9. Error Handling

Follows "never crash, always degrade":

- AI backend unreachable → log warning, use `fallback` text, continue dialog
- AI timeout (>timeout_secs) → log warning, use `fallback` text, continue dialog
- Response violates secrets → log warning, use `fallback` text, continue dialog
- Response is empty → log warning, use `fallback` text, continue dialog
- Invalid API response format → log warning, use `fallback` text, continue dialog
- API key env var unset → log warning at startup, all AI nodes use `fallback`
- `[ai]` section missing from project.toml → AI disabled, all nodes use `fallback`
- AI node with `fallback = None` and AI fails → display "..." (empty response placeholder), log error
- AI thread panics → main thread detects closed channel, disables AI for session, log error

---

## 10. Testing Strategy

**Unit tests (virelai_ai crate):**

`context_test.rs`:
- Build AIContext from test data
- System prompt includes personality, speech style, knowledge
- System prompt includes secrets warning
- System prompt includes node constraints when present
- User prompt includes conversation history
- User prompt includes inventory and flags

`validation_test.rs`:
- Response containing secret → ConstraintViolation
- Clean response → Ok
- Empty response → InvalidResponse
- Response with secret substring (case-insensitive) → ConstraintViolation

`backend_test.rs`:
- Parse valid OpenAI chat completion response JSON → extract text
- Parse error response → appropriate AIError
- Build correct request JSON from AIRequest

**Unit tests (virelai_dialog):**
- Parse TOML with ai_profile section
- Parse TOML without ai_profile (backward compat)
- Parse AI node type
- AI node fields have correct defaults
- Existing dialog files still parse unchanged

**Integration (manual testing):**
- Configure project.toml with local llama.cpp server
- Talk to NPC with AI nodes → generated response appears
- Disable AI → fallback text used
- Kill server → timeout, fallback used
- AI node with `enabled = false` → fallback used immediately
- Conversation history carries across multiple exchanges
- Secrets not revealed in generated responses
