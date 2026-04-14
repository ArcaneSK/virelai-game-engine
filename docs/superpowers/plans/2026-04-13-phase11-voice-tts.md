# Phase 11: Voice & TTS -- Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add voice synthesis via Kokoro 82M (local ONNX) with HTTP API fallback, per-character voice profiles, viseme data pipeline, and AudioEngine voice channel.

**Architecture:** New virelai_voice crate with TTSBackend trait. KokoroBackend for local ONNX inference (behind `kokoro` feature flag). HttpTTSBackend for API fallback. VoiceProfile in dialog TOML. Background voice synthesis thread. AudioEngine extended with voice playback. Viseme timing via proportional phoneme heuristic.

**Tech Stack:** Rust 2021, `ort` 2 (ONNX Runtime), `reqwest` (HTTP TTS), `kira` (audio playback), Kokoro 82M ONNX model.

---

## File Structure

```
crates/
  virelai_voice/
    Cargo.toml
    src/
      lib.rs               # Re-exports
      backend.rs            # TTSBackend trait, TTSRequest, TTSResult, TTSError, VoiceInfo
      kokoro.rs             # KokoroBackend -- ONNX inference (behind #[cfg(feature = "kokoro")])
      http_tts.rs           # HttpTTSBackend -- OpenAI, ElevenLabs
      voice_profile.rs      # VoiceProfile struct
      viseme.rs             # Viseme enum, VisemeEvent, VisemeData
    tests/
      viseme_test.rs        # Viseme lookup and timing tests
      voice_profile_test.rs # Profile parsing and default tests
      backend_test.rs       # TTSRequest construction, HTTP request body building
  virelai_audio/src/
    engine.rs               # Extended with voice channel methods
  virelai_dialog/src/
    dialog.rs               # Add VoiceProfile to DialogFile, voice_file to DialogNode
  virelai_project/src/
    config.rs               # Add VoiceConfig, KokoroConfig, ApiTTSConfig, VoiceFallbackConfig
    settings.rs             # Add voice_volume to PlayerAudioSettings, wire through ResolvedSettings
  virelai_core/src/
    events.rs               # Add VoiceSynthStarted, VoiceSynthCompleted, VoiceSynthFailed
src/
  main.rs                   # Voice CLI commands, voice thread, dialog voice integration
test_project/
  dialogs/innkeeper.toml    # Add [voice_profile] section
  project.toml              # Add [voice] section
  audio/voices/             # Directory for pre-recorded voice files (empty for now)
```

---

### Task 1: Crate Setup & Dependencies

**Files:**
- Modify: `Cargo.toml` (workspace root)
- Create: `crates/virelai_voice/Cargo.toml`
- Create: `crates/virelai_voice/src/lib.rs`
- Create: `crates/virelai_voice/src/backend.rs`
- Create: `crates/virelai_voice/src/kokoro.rs`
- Create: `crates/virelai_voice/src/http_tts.rs`
- Create: `crates/virelai_voice/src/voice_profile.rs`
- Create: `crates/virelai_voice/src/viseme.rs`

- [ ] **Step 1: Add virelai_voice and ort to workspace**

Add to root `Cargo.toml`:
```toml
# [workspace] members -- add:
"crates/virelai_voice",

# [workspace.dependencies] -- add:
virelai_voice = { path = "crates/virelai_voice" }
ort = "2"

# Root [dependencies] -- add:
virelai_voice = { workspace = true }
```

The full `[workspace]` members should be (adding virelai_voice at the end):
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
    "crates/virelai_debug",
    "crates/virelai_editor",
    "crates/virelai_editor_bin",
    "crates/virelai_script",
    "crates/virelai_plugin",
    "crates/virelai_voice",
]
```

- [ ] **Step 2: Create virelai_voice crate**

```toml
# crates/virelai_voice/Cargo.toml
[package]
name = "virelai_voice"
version.workspace = true
edition.workspace = true

[dependencies]
virelai_core.workspace = true
reqwest.workspace = true
serde.workspace = true
serde_json.workspace = true
log.workspace = true

[features]
default = ["kokoro"]
kokoro = ["dep:ort"]

[dependencies.ort]
workspace = true
optional = true

[dev-dependencies]
pretty_assertions.workspace = true
toml.workspace = true
```

Note on `ort` v2: The crate auto-downloads the ONNX Runtime shared library on first build via its `download-binaries` feature (enabled by default in ort 2). No manual setup is needed. On Windows, this places the DLL next to the binary. Verify with `cargo check` that ort compiles cleanly on the target platform.

- [ ] **Step 3: Create lib.rs and stub modules**

```rust
// crates/virelai_voice/src/lib.rs
pub mod backend;
pub mod voice_profile;
pub mod viseme;
pub mod http_tts;

#[cfg(feature = "kokoro")]
pub mod kokoro;
```

Create stub files with a single comment:
```rust
// crates/virelai_voice/src/backend.rs
// TTSBackend trait, TTSRequest, TTSResult, TTSError, VoiceInfo -- implemented in Task 6
```

```rust
// crates/virelai_voice/src/kokoro.rs
// KokoroBackend -- implemented in Task 8
```

```rust
// crates/virelai_voice/src/http_tts.rs
// HttpTTSBackend -- implemented in Task 7
```

```rust
// crates/virelai_voice/src/voice_profile.rs
// VoiceProfile struct -- implemented in Task 5
```

```rust
// crates/virelai_voice/src/viseme.rs
// Viseme types -- implemented in Task 4
```

- [ ] **Step 4: Verify workspace compiles**

Run: `cargo check --workspace`
Expected: compiles with stub files (comments-only modules are valid Rust).

- [ ] **Step 5: Commit**

```bash
git add Cargo.toml crates/virelai_voice/
git commit -m "feat: scaffold virelai_voice crate with ort behind kokoro feature flag"
```

---

### Task 2: Extended Events (virelai_core)

**Files:**
- Modify: `crates/virelai_core/src/events.rs`

- [ ] **Step 1: Add voice synthesis events to EngineEvent**

Add three new variants to the `EngineEvent` enum in `crates/virelai_core/src/events.rs`:

```rust
    /// Voice synthesis started for a dialog node.
    VoiceSynthStarted { node_id: String },
    /// Voice synthesis completed for a dialog node.
    VoiceSynthCompleted { node_id: String },
    /// Voice synthesis failed for a dialog node.
    VoiceSynthFailed { node_id: String, reason: String },
```

Add these after the existing `PluginError` variant, before the closing `}`.

- [ ] **Step 2: Verify compilation**

Run: `cargo check -p virelai_core`

- [ ] **Step 3: Commit**

```bash
git add crates/virelai_core/src/events.rs
git commit -m "feat(core): add VoiceSynth engine events for TTS lifecycle"
```

---

### Task 3: VoiceConfig & Dialog Extensions

**Files:**
- Modify: `crates/virelai_project/src/config.rs`
- Modify: `crates/virelai_project/src/settings.rs`
- Modify: `crates/virelai_dialog/src/dialog.rs`

- [ ] **Step 1: Add VoiceConfig and nested types to ProjectConfig**

Add the following types to `crates/virelai_project/src/config.rs`:

```rust
/// Voice synthesis configuration.
#[derive(Debug, Clone, Deserialize)]
pub struct VoiceConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_voice_provider")]
    pub provider: String,
    #[serde(default = "default_voice_timeout")]
    pub timeout_secs: u32,
    #[serde(default = "default_voice_id")]
    pub default_voice: String,
    #[serde(default)]
    pub kokoro: KokoroConfig,
    #[serde(default)]
    pub api: ApiTTSConfig,
    #[serde(default)]
    pub fallback: Option<VoiceFallbackConfig>,
}

fn default_voice_provider() -> String { "kokoro".to_string() }
fn default_voice_timeout() -> u32 { 10 }
fn default_voice_id() -> String { "af_bella".to_string() }

impl Default for VoiceConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            provider: default_voice_provider(),
            timeout_secs: default_voice_timeout(),
            default_voice: default_voice_id(),
            kokoro: KokoroConfig::default(),
            api: ApiTTSConfig::default(),
            fallback: None,
        }
    }
}

/// Local Kokoro TTS model settings.
#[derive(Debug, Clone, Deserialize)]
pub struct KokoroConfig {
    #[serde(default = "default_kokoro_model_path")]
    pub model_path: String,
}

fn default_kokoro_model_path() -> String {
    "~/.virelai/models/kokoro-82m.onnx".to_string()
}

impl Default for KokoroConfig {
    fn default() -> Self {
        Self { model_path: default_kokoro_model_path() }
    }
}

/// HTTP API TTS settings (OpenAI, ElevenLabs).
#[derive(Debug, Clone, Deserialize)]
pub struct ApiTTSConfig {
    #[serde(default = "default_tts_base_url")]
    pub base_url: String,
    #[serde(default = "default_tts_api_key_env")]
    pub api_key_env: String,
    #[serde(default = "default_tts_model")]
    pub model: String,
}

fn default_tts_base_url() -> String { "https://api.openai.com/v1".to_string() }
fn default_tts_api_key_env() -> String { "OPENAI_API_KEY".to_string() }
fn default_tts_model() -> String { "tts-1".to_string() }

impl Default for ApiTTSConfig {
    fn default() -> Self {
        Self {
            base_url: default_tts_base_url(),
            api_key_env: default_tts_api_key_env(),
            model: default_tts_model(),
        }
    }
}

/// Fallback TTS provider configuration.
#[derive(Debug, Clone, Deserialize)]
pub struct VoiceFallbackConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_voice_provider")]
    pub provider: String,
}
```

Then add the `voice` field to `ProjectConfig`:
```rust
pub struct ProjectConfig {
    // ... existing fields ...
    #[serde(default)]
    pub voice: VoiceConfig,
}
```

Place `pub voice: VoiceConfig` after the existing `pub plugins: PluginsConfig` field.

- [ ] **Step 2: Add voice_volume to PlayerAudioSettings**

In `crates/virelai_project/src/settings.rs`, add to `PlayerAudioSettings`:

```rust
pub struct PlayerAudioSettings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub music_volume: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sfx_volume: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice_volume: Option<u32>,
}
```

Also update `ResolvedSettings` to include a `voice_volume` field:
- Add `voice_volume: u32` field to the struct.
- In `ResolvedSettings::merge()`, resolve it: `voice_volume: player.audio.voice_volume.unwrap_or(100)`.
- Add accessor: `pub fn voice_volume(&self) -> u32 { self.voice_volume }`
- Add setter: `pub fn set_voice_volume(&mut self, vol: u32) { self.voice_volume = vol; }`
- Update `to_player_settings()` to include `voice_volume: Some(self.voice_volume)`.

- [ ] **Step 3: Add VoiceProfile to DialogFile and voice_file to DialogNode**

In `crates/virelai_dialog/src/dialog.rs`, add the VoiceProfile struct:

```rust
/// Per-character voice settings for TTS synthesis.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct VoiceProfile {
    #[serde(default = "default_voice_id")]
    pub voice_id: String,
    #[serde(default = "default_pitch")]
    pub pitch: f32,
    #[serde(default = "default_speed")]
    pub speed: f32,
    #[serde(default)]
    pub clone_sample: Option<String>,
}

fn default_voice_id() -> String { "af_bella".to_string() }
fn default_pitch() -> f32 { 1.0 }
fn default_speed() -> f32 { 1.0 }
```

Add to `DialogFile`:
```rust
pub struct DialogFile {
    pub meta: DialogMeta,
    #[serde(default)]
    pub ai_profile: Option<AIProfile>,
    #[serde(default)]
    pub voice_profile: Option<VoiceProfile>,
    pub nodes: Vec<DialogNode>,
}
```

Add to `DialogNode`:
```rust
pub struct DialogNode {
    // ... existing fields ...
    /// Pre-recorded voice audio file path. If set, played instead of TTS synthesis.
    #[serde(default)]
    pub voice_file: Option<String>,
}
```

- [ ] **Step 4: Verify backward compatibility**

Run: `cargo test --workspace`
Expected: all existing tests pass. The new fields use `#[serde(default)]` so existing TOML files parse without them.

- [ ] **Step 5: Commit**

```bash
git add crates/virelai_project/src/config.rs crates/virelai_project/src/settings.rs crates/virelai_dialog/src/dialog.rs
git commit -m "feat: add VoiceConfig, voice_volume, VoiceProfile, and voice_file to project/dialog types"
```

---

### Task 4: Viseme Types (TDD) -- virelai_voice

**Files:**
- Replace: `crates/virelai_voice/src/viseme.rs`
- Create: `crates/virelai_voice/tests/viseme_test.rs`

- [ ] **Step 1: Write tests first**

Create `crates/virelai_voice/tests/viseme_test.rs`:

```rust
use virelai_voice::viseme::{Viseme, VisemeData, VisemeEvent, phoneme_to_viseme};

#[test]
fn phoneme_p_maps_to_pp() {
    assert_eq!(phoneme_to_viseme("p"), Viseme::PP);
    assert_eq!(phoneme_to_viseme("b"), Viseme::PP);
    assert_eq!(phoneme_to_viseme("m"), Viseme::PP);
}

#[test]
fn phoneme_f_maps_to_ff() {
    assert_eq!(phoneme_to_viseme("f"), Viseme::FF);
    assert_eq!(phoneme_to_viseme("v"), Viseme::FF);
}

#[test]
fn phoneme_th_maps_to_th() {
    assert_eq!(phoneme_to_viseme("T"), Viseme::TH);  // voiceless th
    assert_eq!(phoneme_to_viseme("D"), Viseme::TH);  // voiced th
}

#[test]
fn phoneme_vowel_a_maps_to_aa() {
    assert_eq!(phoneme_to_viseme("A"), Viseme::AA);
}

#[test]
fn unknown_phoneme_maps_to_silent() {
    assert_eq!(phoneme_to_viseme("???"), Viseme::Silent);
}

#[test]
fn viseme_at_returns_correct_viseme() {
    let data = VisemeData {
        events: vec![
            VisemeEvent { time_ms: 0, viseme: Viseme::PP, duration_ms: 100 },
            VisemeEvent { time_ms: 100, viseme: Viseme::AA, duration_ms: 200 },
            VisemeEvent { time_ms: 300, viseme: Viseme::Silent, duration_ms: 100 },
        ],
        total_duration_ms: 400,
    };
    assert_eq!(data.viseme_at(0), Viseme::PP);
    assert_eq!(data.viseme_at(50), Viseme::PP);
    assert_eq!(data.viseme_at(100), Viseme::AA);
    assert_eq!(data.viseme_at(250), Viseme::AA);
    assert_eq!(data.viseme_at(300), Viseme::Silent);
    assert_eq!(data.viseme_at(500), Viseme::Silent); // past end
}

#[test]
fn viseme_at_empty_returns_silent() {
    let data = VisemeData {
        events: vec![],
        total_duration_ms: 0,
    };
    assert_eq!(data.viseme_at(0), Viseme::Silent);
    assert_eq!(data.viseme_at(100), Viseme::Silent);
}

#[test]
fn is_finished_works() {
    let data = VisemeData {
        events: vec![
            VisemeEvent { time_ms: 0, viseme: Viseme::PP, duration_ms: 100 },
        ],
        total_duration_ms: 100,
    };
    assert!(!data.is_finished(50));
    assert!(data.is_finished(100));
    assert!(data.is_finished(200));
}
```

- [ ] **Step 2: Implement viseme.rs**

Replace `crates/virelai_voice/src/viseme.rs`:

```rust
use serde::{Deserialize, Serialize};

/// Standard 13-viseme set (Rhubarb / Oculus compatible).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Viseme {
    Silent,  // mouth closed
    PP,      // p, b, m
    FF,      // f, v
    TH,      // th (voiced and voiceless)
    DD,      // d, t, n
    KK,      // k, g
    CH,      // ch, j, sh
    SS,      // s, z
    NN,      // n, l
    RR,      // r
    AA,      // open vowel (a)
    EE,      // front vowel (e, i)
    OO,      // round vowel (o, u)
}

/// A single viseme event with timing.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VisemeEvent {
    pub time_ms: u32,
    pub viseme: Viseme,
    pub duration_ms: u32,
}

/// Complete viseme timeline for an audio clip.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VisemeData {
    pub events: Vec<VisemeEvent>,
    pub total_duration_ms: u32,
}

impl VisemeData {
    /// Returns the active viseme at the given elapsed time in milliseconds.
    /// Returns Silent if no events or past the end.
    pub fn viseme_at(&self, elapsed_ms: u32) -> Viseme {
        // Walk events in reverse to find the last event that starts at or before elapsed_ms.
        for event in self.events.iter().rev() {
            if elapsed_ms >= event.time_ms {
                return event.viseme;
            }
        }
        Viseme::Silent
    }

    /// Whether the viseme timeline has finished at the given elapsed time.
    pub fn is_finished(&self, elapsed_ms: u32) -> bool {
        elapsed_ms >= self.total_duration_ms
    }
}

/// Map a phoneme string (IPA or ASCII) to a viseme.
/// Returns Viseme::Silent for unrecognized phonemes.
///
/// This uses a simplified lookup covering common English phonemes.
/// The exact phoneme set depends on the phonemizer used (espeak-ng / misaki).
/// The implementer should extend this table based on the actual phoneme IDs
/// produced by the Kokoro phonemizer.
pub fn phoneme_to_viseme(phoneme: &str) -> Viseme {
    match phoneme {
        // Bilabial stops and nasal
        "p" | "b" | "m" => Viseme::PP,
        // Labiodental fricatives
        "f" | "v" => Viseme::FF,
        // Dental fricatives (IPA: theta, eth)
        "T" | "D" | "\u{03B8}" | "\u{00F0}" => Viseme::TH,
        // Alveolar stops and nasal
        "d" | "t" => Viseme::DD,
        // Velar stops
        "k" | "g" | "N" => Viseme::KK,
        // Post-alveolar / affricate
        "S" | "Z" | "tS" | "dZ" | "\u{0283}" | "\u{0292}" => Viseme::CH,
        // Alveolar sibilants
        "s" | "z" => Viseme::SS,
        // Alveolar lateral and nasal
        "n" | "l" => Viseme::NN,
        // Rhotic
        "r" | "R" | "\u{0279}" => Viseme::RR,
        // Open vowels
        "A" | "a" | "Q" | "\u{0251}" | "\u{0252}" | "aI" | "aU" => Viseme::AA,
        // Front vowels
        "i" | "I" | "e" | "E" | "eI" | "\u{025B}" => Viseme::EE,
        // Round vowels
        "o" | "O" | "u" | "U" | "oU" | "\u{0254}" | "\u{0259}" | "@" => Viseme::OO,
        // Glottal and approximants -- treat as silent/neutral
        "h" | "w" | "j" | "?" => Viseme::Silent,
        // Unknown
        _ => Viseme::Silent,
    }
}

/// Standard relative duration weights for phoneme types.
/// Used by the proportional heuristic to estimate per-phoneme timing.
/// Vowels get more time, stops get less.
pub fn phoneme_duration_weight(phoneme: &str) -> f32 {
    let viseme = phoneme_to_viseme(phoneme);
    match viseme {
        Viseme::Silent => 0.5,
        Viseme::PP | Viseme::DD | Viseme::KK => 0.6,  // stops are short
        Viseme::FF | Viseme::TH | Viseme::SS | Viseme::CH => 0.8, // fricatives
        Viseme::NN | Viseme::RR => 0.9, // sonorants
        Viseme::AA | Viseme::EE | Viseme::OO => 1.2,  // vowels are longer
    }
}

/// Build a VisemeData from a phoneme sequence and total audio duration.
/// Uses the proportional duration heuristic:
/// 1. Sum all phoneme weights
/// 2. Each phoneme gets (weight / total_weight) * total_duration_ms
/// 3. Adjacent identical visemes are merged
pub fn build_viseme_data(phonemes: &[&str], total_duration_ms: u32) -> VisemeData {
    if phonemes.is_empty() {
        return VisemeData { events: vec![], total_duration_ms };
    }

    // Calculate weights and total
    let weights: Vec<f32> = phonemes.iter().map(|p| phoneme_duration_weight(p)).collect();
    let total_weight: f32 = weights.iter().sum();
    if total_weight == 0.0 {
        return VisemeData { events: vec![], total_duration_ms };
    }

    // Assign durations and build raw events
    let mut events: Vec<VisemeEvent> = Vec::new();
    let mut current_time_ms: f32 = 0.0;

    for (i, phoneme) in phonemes.iter().enumerate() {
        let viseme = phoneme_to_viseme(phoneme);
        let duration = (weights[i] / total_weight) * total_duration_ms as f32;
        let duration_ms = duration.round() as u32;
        let time_ms = current_time_ms.round() as u32;

        // Merge with previous if same viseme
        if let Some(last) = events.last_mut() {
            if last.viseme == viseme {
                last.duration_ms += duration_ms;
                current_time_ms += duration;
                continue;
            }
        }

        events.push(VisemeEvent { time_ms, viseme, duration_ms });
        current_time_ms += duration;
    }

    VisemeData { events, total_duration_ms }
}
```

- [ ] **Step 3: Run tests**

Run: `cargo test -p virelai_voice`
Expected: all viseme tests pass.

- [ ] **Step 4: Commit**

```bash
git add crates/virelai_voice/src/viseme.rs crates/virelai_voice/tests/viseme_test.rs
git commit -m "feat(voice): add Viseme types, phoneme-to-viseme lookup, proportional timing heuristic (TDD)"
```

---

### Task 5: VoiceProfile Type (TDD) -- virelai_voice

**Files:**
- Replace: `crates/virelai_voice/src/voice_profile.rs`
- Create: `crates/virelai_voice/tests/voice_profile_test.rs`

- [ ] **Step 1: Write tests first**

Create `crates/virelai_voice/tests/voice_profile_test.rs`:

```rust
use virelai_voice::voice_profile::VoiceProfile;

#[test]
fn voice_profile_defaults() {
    let profile = VoiceProfile::default();
    assert_eq!(profile.voice_id, "af_bella");
    assert_eq!(profile.pitch, 1.0);
    assert_eq!(profile.speed, 1.0);
    assert!(profile.clone_sample.is_none());
}

#[test]
fn voice_profile_from_toml() {
    let toml_str = r#"
        voice_id = "am_michael"
        pitch = 0.95
        speed = 0.9
    "#;
    let profile: VoiceProfile = toml::from_str(toml_str).unwrap();
    assert_eq!(profile.voice_id, "am_michael");
    assert_eq!(profile.pitch, 0.95);
    assert_eq!(profile.speed, 0.9);
    assert!(profile.clone_sample.is_none());
}

#[test]
fn voice_profile_with_clone_sample() {
    let toml_str = r#"
        voice_id = "af_bella"
        pitch = 1.0
        speed = 1.0
        clone_sample = "audio/voices/innkeeper_sample.wav"
    "#;
    let profile: VoiceProfile = toml::from_str(toml_str).unwrap();
    assert_eq!(profile.clone_sample.as_deref(), Some("audio/voices/innkeeper_sample.wav"));
}

#[test]
fn voice_profile_partial_toml_uses_defaults() {
    let toml_str = r#"
        voice_id = "bf_emma"
    "#;
    let profile: VoiceProfile = toml::from_str(toml_str).unwrap();
    assert_eq!(profile.voice_id, "bf_emma");
    assert_eq!(profile.pitch, 1.0);
    assert_eq!(profile.speed, 1.0);
}
```

- [ ] **Step 2: Implement voice_profile.rs**

Replace `crates/virelai_voice/src/voice_profile.rs`:

```rust
use serde::{Deserialize, Serialize};

/// Per-character voice profile for TTS synthesis.
/// Defined in dialog TOML `[voice_profile]` section.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoiceProfile {
    #[serde(default = "default_voice_id")]
    pub voice_id: String,
    #[serde(default = "default_pitch")]
    pub pitch: f32,
    #[serde(default = "default_speed")]
    pub speed: f32,
    /// Path to reference audio for voice cloning. Reserved for future use.
    /// Kokoro 82M does not support arbitrary cloning -- this field exists
    /// for forward compatibility. If set, a warning is logged and voice_id
    /// is used instead.
    #[serde(default)]
    pub clone_sample: Option<String>,
}

fn default_voice_id() -> String { "af_bella".to_string() }
fn default_pitch() -> f32 { 1.0 }
fn default_speed() -> f32 { 1.0 }

impl Default for VoiceProfile {
    fn default() -> Self {
        Self {
            voice_id: default_voice_id(),
            pitch: default_pitch(),
            speed: default_speed(),
            clone_sample: None,
        }
    }
}
```

Note: The `VoiceProfile` in `virelai_dialog::dialog` (Task 3) and this one in `virelai_voice::voice_profile` are intentionally separate types. The dialog crate's version is for TOML deserialization from dialog files. The voice crate's version can be used for runtime construction and passed to the TTS backend. They share the same field names, so conversion is trivial (field-by-field copy). This avoids a dependency from virelai_dialog on virelai_voice.

- [ ] **Step 3: Run tests**

Run: `cargo test -p virelai_voice`
Expected: all voice_profile tests pass.

- [ ] **Step 4: Commit**

```bash
git add crates/virelai_voice/src/voice_profile.rs crates/virelai_voice/tests/voice_profile_test.rs
git commit -m "feat(voice): add VoiceProfile with serde defaults and clone_sample reservation (TDD)"
```

---

### Task 6: TTSBackend Trait -- virelai_voice

**Files:**
- Replace: `crates/virelai_voice/src/backend.rs`

- [ ] **Step 1: Implement backend.rs with trait and supporting types**

Replace `crates/virelai_voice/src/backend.rs`:

```rust
use std::path::PathBuf;
use crate::viseme::VisemeData;

/// Errors from voice synthesis.
#[derive(Debug)]
pub enum TTSError {
    /// The ONNX model file was not found at the expected path.
    ModelNotFound(String),
    /// Voice synthesis failed during inference or processing.
    SynthesisFailed(String),
    /// HTTP or network failure (API TTS only).
    NetworkError(String),
    /// Request timed out.
    Timeout,
    /// TTS is disabled at the project level.
    Disabled,
    /// Voice cloning from sample failed.
    CloneFailed(String),
}

impl std::fmt::Display for TTSError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ModelNotFound(msg) => write!(f, "model not found: {}", msg),
            Self::SynthesisFailed(msg) => write!(f, "synthesis failed: {}", msg),
            Self::NetworkError(msg) => write!(f, "network error: {}", msg),
            Self::Timeout => write!(f, "request timed out"),
            Self::Disabled => write!(f, "TTS is disabled"),
            Self::CloneFailed(msg) => write!(f, "voice cloning failed: {}", msg),
        }
    }
}

/// How to interpret the raw audio bytes in TTSResult.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioFormat {
    /// Raw f32 PCM samples (Kokoro output). Single channel.
    PcmF32,
    /// WAV file with header (HTTP API output, pre-recorded files).
    Wav,
}

/// Request for voice synthesis.
#[derive(Debug, Clone)]
pub struct TTSRequest {
    pub text: String,
    pub voice_id: String,
    pub pitch: f32,
    pub speed: f32,
    pub clone_sample: Option<PathBuf>,
}

/// Result of a successful voice synthesis.
pub struct TTSResult {
    pub audio_data: Vec<u8>,
    pub format: AudioFormat,
    pub sample_rate: u32,
    pub visemes: Option<VisemeData>,
}

/// Metadata about an available voice.
#[derive(Debug, Clone)]
pub struct VoiceInfo {
    pub id: String,
    pub name: String,
    pub language: String,
}

/// Trait for TTS backends. Synchronous -- called from the voice worker thread.
/// The voice thread owns the backend exclusively (Send bound, not Send + Sync).
/// CLI commands (voice list, voice test) construct their own backend instance.
pub trait TTSBackend: Send {
    /// Synthesize speech from text. Returns audio bytes and optional viseme data.
    fn synthesize(&self, request: TTSRequest) -> Result<TTSResult, TTSError>;

    /// List available voices for this backend.
    fn available_voices(&self) -> Vec<VoiceInfo>;
}
```

- [ ] **Step 2: Verify compilation**

Run: `cargo check -p virelai_voice`

- [ ] **Step 3: Commit**

```bash
git add crates/virelai_voice/src/backend.rs
git commit -m "feat(voice): define TTSBackend trait with TTSRequest, TTSResult, TTSError, AudioFormat"
```

---

### Task 7: HttpTTSBackend (TDD) -- virelai_voice

**Files:**
- Replace: `crates/virelai_voice/src/http_tts.rs`
- Create: `crates/virelai_voice/tests/backend_test.rs`

- [ ] **Step 1: Write tests first**

Create `crates/virelai_voice/tests/backend_test.rs`:

```rust
use virelai_voice::http_tts::{HttpTTSBackend, TTSProvider};
use virelai_voice::backend::TTSRequest;

#[test]
fn openai_request_body_format() {
    let body = HttpTTSBackend::build_openai_request_body("tts-1", "Hello world", "alloy", 1.0);
    let json: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(json["model"], "tts-1");
    assert_eq!(json["input"], "Hello world");
    assert_eq!(json["voice"], "alloy");
    assert_eq!(json["response_format"], "wav");
}

#[test]
fn elevenlabs_request_body_format() {
    let body = HttpTTSBackend::build_elevenlabs_request_body("Hello world", "eleven_turbo_v2_5");
    let json: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(json["text"], "Hello world");
    assert_eq!(json["model_id"], "eleven_turbo_v2_5");
    assert!(json["voice_settings"]["stability"].is_number());
    assert!(json["voice_settings"]["similarity_boost"].is_number());
}

#[test]
fn openai_voices_list_is_nonempty() {
    let backend = HttpTTSBackend::new(
        TTSProvider::OpenAI,
        "https://api.openai.com/v1".to_string(),
        None,
        "tts-1".to_string(),
        10,
    );
    let voices = backend.available_voices();
    assert!(!voices.is_empty());
    assert!(voices.iter().any(|v| v.id == "alloy"));
}

#[test]
fn elevenlabs_voices_list_is_nonempty() {
    let backend = HttpTTSBackend::new(
        TTSProvider::ElevenLabs,
        "https://api.elevenlabs.io/v1".to_string(),
        None,
        "eleven_turbo_v2_5".to_string(),
        10,
    );
    let voices = backend.available_voices();
    assert!(!voices.is_empty());
}

#[test]
fn tts_request_construction() {
    let request = TTSRequest {
        text: "Hello, welcome to Virelai".to_string(),
        voice_id: "af_bella".to_string(),
        pitch: 1.0,
        speed: 1.0,
        clone_sample: None,
    };
    assert_eq!(request.text, "Hello, welcome to Virelai");
    assert_eq!(request.voice_id, "af_bella");
}
```

- [ ] **Step 2: Implement http_tts.rs**

Replace `crates/virelai_voice/src/http_tts.rs`:

```rust
use crate::backend::{AudioFormat, TTSBackend, TTSError, TTSRequest, TTSResult, VoiceInfo};

/// Supported HTTP TTS providers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TTSProvider {
    OpenAI,
    ElevenLabs,
}

/// HTTP-based TTS backend targeting OpenAI or ElevenLabs APIs.
/// Follows the same pattern as virelai_ai::HttpBackend.
pub struct HttpTTSBackend {
    provider: TTSProvider,
    base_url: String,
    api_key: Option<String>,
    model: String,
    client: reqwest::blocking::Client,
}

impl HttpTTSBackend {
    pub fn new(
        provider: TTSProvider,
        base_url: String,
        api_key: Option<String>,
        model: String,
        timeout_secs: u32,
    ) -> Self {
        let client = reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(timeout_secs as u64))
            .build()
            .unwrap_or_default();
        Self { provider, base_url, api_key, model, client }
    }

    /// Build JSON request body for OpenAI TTS API.
    pub fn build_openai_request_body(model: &str, text: &str, voice: &str, speed: f32) -> String {
        let body = serde_json::json!({
            "model": model,
            "input": text,
            "voice": voice,
            "speed": speed,
            "response_format": "wav",
        });
        body.to_string()
    }

    /// Build JSON request body for ElevenLabs TTS API.
    pub fn build_elevenlabs_request_body(text: &str, model_id: &str) -> String {
        let body = serde_json::json!({
            "text": text,
            "model_id": model_id,
            "voice_settings": {
                "stability": 0.5,
                "similarity_boost": 0.75,
            },
        });
        body.to_string()
    }

    /// Known OpenAI TTS voices (hardcoded -- these are fixed by the API).
    fn openai_voices() -> Vec<VoiceInfo> {
        vec![
            VoiceInfo { id: "alloy".into(), name: "Alloy".into(), language: "en".into() },
            VoiceInfo { id: "echo".into(), name: "Echo".into(), language: "en".into() },
            VoiceInfo { id: "fable".into(), name: "Fable".into(), language: "en".into() },
            VoiceInfo { id: "onyx".into(), name: "Onyx".into(), language: "en".into() },
            VoiceInfo { id: "nova".into(), name: "Nova".into(), language: "en".into() },
            VoiceInfo { id: "shimmer".into(), name: "Shimmer".into(), language: "en".into() },
        ]
    }

    /// Known ElevenLabs voices (subset -- the full list requires API call).
    fn elevenlabs_voices() -> Vec<VoiceInfo> {
        vec![
            VoiceInfo { id: "21m00Tcm4TlvDq8ikWAM".into(), name: "Rachel".into(), language: "en".into() },
            VoiceInfo { id: "AZnzlk1XvdvUeBnXmlld".into(), name: "Domi".into(), language: "en".into() },
            VoiceInfo { id: "EXAVITQu4vr4xnSDxMaL".into(), name: "Bella".into(), language: "en".into() },
            VoiceInfo { id: "MF3mGyEYCl7XYWbV9V6O".into(), name: "Elli".into(), language: "en".into() },
        ]
    }
}

impl TTSBackend for HttpTTSBackend {
    fn synthesize(&self, request: TTSRequest) -> Result<TTSResult, TTSError> {
        let (url, body) = match self.provider {
            TTSProvider::OpenAI => {
                let url = format!("{}/audio/speech", self.base_url);
                let body = Self::build_openai_request_body(
                    &self.model, &request.text, &request.voice_id, request.speed,
                );
                (url, body)
            }
            TTSProvider::ElevenLabs => {
                let url = format!(
                    "{}/text-to-speech/{}",
                    self.base_url, request.voice_id
                );
                let body = Self::build_elevenlabs_request_body(&request.text, &self.model);
                (url, body)
            }
        };

        let mut http_request = self.client
            .post(&url)
            .header("Content-Type", "application/json")
            .body(body);

        if let Some(ref key) = self.api_key {
            http_request = match self.provider {
                TTSProvider::OpenAI => http_request.header("Authorization", format!("Bearer {}", key)),
                TTSProvider::ElevenLabs => http_request.header("xi-api-key", key),
            };
        }

        let response = http_request.send().map_err(|e| {
            if e.is_timeout() {
                TTSError::Timeout
            } else {
                TTSError::NetworkError(e.to_string())
            }
        })?;

        let status = response.status();
        if !status.is_success() {
            let error_body = response.text().unwrap_or_default();
            return Err(TTSError::NetworkError(format!("HTTP {}: {}", status, error_body)));
        }

        let audio_data = response.bytes()
            .map_err(|e| TTSError::NetworkError(format!("failed to read response: {}", e)))?
            .to_vec();

        Ok(TTSResult {
            audio_data,
            format: AudioFormat::Wav,
            sample_rate: 24000, // Both OpenAI and ElevenLabs default to 24kHz WAV
            visemes: None,      // HTTP APIs do not return phoneme timing data
        })
    }

    fn available_voices(&self) -> Vec<VoiceInfo> {
        match self.provider {
            TTSProvider::OpenAI => Self::openai_voices(),
            TTSProvider::ElevenLabs => Self::elevenlabs_voices(),
        }
    }
}
```

- [ ] **Step 3: Run tests**

Run: `cargo test -p virelai_voice`
Expected: all backend_test tests pass. These tests validate request body format and voice lists without making actual HTTP calls.

- [ ] **Step 4: Commit**

```bash
git add crates/virelai_voice/src/http_tts.rs crates/virelai_voice/tests/backend_test.rs
git commit -m "feat(voice): implement HttpTTSBackend for OpenAI and ElevenLabs TTS APIs (TDD)"
```

---

### Task 8: KokoroBackend -- virelai_voice

**Files:**
- Replace: `crates/virelai_voice/src/kokoro.rs`

**IMPORTANT: This is the hardest task in Phase 11.** The Kokoro 82M ONNX model has specific tensor input/output formats that the implementer must study from reference implementations. This plan provides the architecture and key function signatures, but the exact tensor shapes, phonemizer integration, and voice embedding format must be adapted from:

- `kokoroxide` crate on crates.io (Rust implementation)
- `tts-rs` on GitHub (https://github.com/rishiskhare/tts-rs) (another Rust impl)
- The Kokoro model card on HuggingFace (https://huggingface.co/onnx-community/Kokoro-82M-v1.0-ONNX)

Do NOT try to guess tensor dimensions. Study the reference code.

- [ ] **Step 1: Implement KokoroBackend skeleton**

Replace `crates/virelai_voice/src/kokoro.rs`:

```rust
#![cfg(feature = "kokoro")]

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use ort::Session;

use crate::backend::{AudioFormat, TTSBackend, TTSError, TTSRequest, TTSResult, VoiceInfo};
use crate::viseme::{build_viseme_data, VisemeData};

/// Local TTS backend using the Kokoro 82M ONNX model.
///
/// Loads the ONNX model once via ort::Session and caches voice embeddings.
/// Synthesis flow: tokenize -> build tensors -> ONNX inference -> audio.
///
/// Voice cloning (clone_sample) is NOT supported by Kokoro 82M.
/// If a clone_sample is provided, a warning is logged and the base voice_id is used.
pub struct KokoroBackend {
    session: Session,
    voices_dir: PathBuf,
    embedding_cache: HashMap<String, Vec<f32>>,
}

impl KokoroBackend {
    /// Create a new KokoroBackend by loading the ONNX model.
    ///
    /// # Arguments
    /// * `model_path` - Path to the kokoro-82m.onnx file
    /// * `voices_dir` - Directory containing voice embedding files (optional,
    ///   can be empty if using built-in voice IDs)
    pub fn new(model_path: &Path, voices_dir: &Path) -> Result<Self, TTSError> {
        if !model_path.exists() {
            return Err(TTSError::ModelNotFound(
                format!("Kokoro model not found at: {}", model_path.display()),
            ));
        }

        let session = Session::builder()
            .and_then(|builder| builder.commit_from_file(model_path))
            .map_err(|e| TTSError::SynthesisFailed(
                format!("Failed to load ONNX model: {}", e),
            ))?;

        Ok(Self {
            session,
            voices_dir: voices_dir.to_path_buf(),
            embedding_cache: HashMap::new(),
        })
    }

    /// Tokenize text into phoneme IDs.
    ///
    /// IMPLEMENTER NOTE: The exact tokenization depends on the Kokoro model version.
    /// Reference implementations (kokoroxide, tts-rs) show the phonemizer pipeline:
    /// 1. Text normalization
    /// 2. Grapheme-to-phoneme conversion (espeak-ng or misaki)
    /// 3. Phoneme-to-token-ID mapping using the model's vocabulary
    ///
    /// This function should return both the token IDs (for ONNX input) and the
    /// phoneme strings (for viseme generation).
    fn tokenize(&self, text: &str) -> Result<(Vec<i64>, Vec<String>), TTSError> {
        // TODO: Implement tokenization based on reference implementations.
        // The kokoroxide crate's tokenizer module shows the exact mapping.
        // For now, return an error indicating the tokenizer needs implementation.
        Err(TTSError::SynthesisFailed(
            "Tokenizer not yet implemented -- study kokoroxide/tts-rs for phonemizer pipeline".into()
        ))
    }

    /// Load or retrieve cached voice embedding for a voice_id.
    ///
    /// IMPLEMENTER NOTE: Kokoro 82M includes 26 built-in voices.
    /// Voice embeddings may be:
    /// - Bundled in the ONNX model and selected by voice ID string
    /// - Loaded from separate .npy/.bin files in the voices_dir
    /// Check the reference implementations for the exact format.
    fn load_voice_embedding(&mut self, voice_id: &str) -> Result<Vec<f32>, TTSError> {
        if let Some(cached) = self.embedding_cache.get(voice_id) {
            return Ok(cached.clone());
        }

        // TODO: Load voice embedding from model or file.
        // The kokoroxide crate shows how voice embeddings are structured.
        Err(TTSError::SynthesisFailed(
            format!("Voice embedding loader not yet implemented for '{}'", voice_id)
        ))
    }

    /// Run ONNX inference to produce audio waveform.
    ///
    /// IMPLEMENTER NOTE: The exact input/output tensor names and shapes
    /// depend on the model version. Study the reference implementations:
    ///
    /// Typical pattern:
    /// - Input: token_ids [1, seq_len] as i64, voice_embedding [1, embed_dim] as f32
    /// - Output: audio waveform [1, num_samples] as f32
    ///
    /// The `ort` crate v2 API uses:
    ///   session.run(ort::inputs![tensor1, tensor2]?)?
    ///
    /// The output is raw f32 PCM at 24000 Hz sample rate.
    fn run_inference(
        &self,
        _token_ids: &[i64],
        _voice_embedding: &[f32],
        _speed: f32,
    ) -> Result<Vec<f32>, TTSError> {
        // TODO: Implement ONNX inference.
        Err(TTSError::SynthesisFailed(
            "ONNX inference not yet implemented -- study kokoroxide/tts-rs for tensor format".into()
        ))
    }

    /// Generate viseme timing data from phonemes and audio duration.
    fn generate_visemes(&self, phonemes: &[String], audio_duration_ms: u32) -> VisemeData {
        let phoneme_refs: Vec<&str> = phonemes.iter().map(|s| s.as_str()).collect();
        build_viseme_data(&phoneme_refs, audio_duration_ms)
    }

    /// Convert raw f32 PCM samples to bytes for TTSResult.
    fn pcm_to_bytes(samples: &[f32]) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(samples.len() * 4);
        for sample in samples {
            bytes.extend_from_slice(&sample.to_le_bytes());
        }
        bytes
    }
}

impl TTSBackend for KokoroBackend {
    fn synthesize(&self, request: TTSRequest) -> Result<TTSResult, TTSError> {
        // Warn about unsupported voice cloning
        if request.clone_sample.is_some() {
            log::warn!(
                "Voice cloning not yet supported by Kokoro 82M. Using base voice_id '{}' instead.",
                request.voice_id
            );
        }

        // Step 1: Tokenize text to phoneme IDs and phoneme strings
        let (token_ids, phonemes) = self.tokenize(&request.text)?;

        // Step 2: Load voice embedding (requires &mut self for caching)
        // Note: This requires interior mutability or restructuring for the trait's &self.
        // The implementer should use a RefCell or Mutex for the embedding_cache,
        // or make load_voice_embedding take &self with a Mutex<HashMap>.
        let voice_embedding = vec![]; // Placeholder -- see load_voice_embedding

        // Step 3: Run ONNX inference
        let audio_samples = self.run_inference(&token_ids, &voice_embedding, request.speed)?;

        // Step 4: Calculate duration and generate visemes
        let sample_rate = 24000_u32;
        let duration_ms = (audio_samples.len() as f32 / sample_rate as f32 * 1000.0) as u32;
        let visemes = self.generate_visemes(&phonemes, duration_ms);

        // Step 5: Convert to bytes and return
        let audio_data = Self::pcm_to_bytes(&audio_samples);

        Ok(TTSResult {
            audio_data,
            format: AudioFormat::PcmF32,
            sample_rate,
            visemes: Some(visemes),
        })
    }

    fn available_voices(&self) -> Vec<VoiceInfo> {
        // Kokoro 82M built-in voices (26 voices across 9 languages).
        // Source: https://huggingface.co/onnx-community/Kokoro-82M-v1.0-ONNX
        vec![
            VoiceInfo { id: "af_bella".into(), name: "Bella (American Female)".into(), language: "en-us".into() },
            VoiceInfo { id: "af_nicole".into(), name: "Nicole (American Female)".into(), language: "en-us".into() },
            VoiceInfo { id: "af_sarah".into(), name: "Sarah (American Female)".into(), language: "en-us".into() },
            VoiceInfo { id: "af_sky".into(), name: "Sky (American Female)".into(), language: "en-us".into() },
            VoiceInfo { id: "am_adam".into(), name: "Adam (American Male)".into(), language: "en-us".into() },
            VoiceInfo { id: "am_michael".into(), name: "Michael (American Male)".into(), language: "en-us".into() },
            VoiceInfo { id: "bf_emma".into(), name: "Emma (British Female)".into(), language: "en-gb".into() },
            VoiceInfo { id: "bf_isabella".into(), name: "Isabella (British Female)".into(), language: "en-gb".into() },
            VoiceInfo { id: "bm_george".into(), name: "George (British Male)".into(), language: "en-gb".into() },
            VoiceInfo { id: "bm_lewis".into(), name: "Lewis (British Male)".into(), language: "en-gb".into() },
            // Additional voices exist for other languages (ja, zh, ko, fr, es, hi, it, pt-br).
            // The implementer should populate the full list from the model's voice directory
            // or reference the Kokoro model card for the complete voice inventory.
        ]
    }
}
```

- [ ] **Step 2: Verify compilation with kokoro feature**

Run: `cargo check -p virelai_voice --features kokoro`
Expected: compiles. The TODO methods return errors but are structurally valid.

Note: The `ort` crate will download the ONNX Runtime shared library on first build. This may take a minute. If ort fails to compile on Windows, check:
1. MSVC build tools are installed
2. The `ORT_USE_CUDA` env var is not set (CPU-only is fine for dev)
3. ort v2's `download-binaries` feature is enabled (it is by default)

- [ ] **Step 3: Verify compilation without kokoro feature**

Run: `cargo check -p virelai_voice --no-default-features`
Expected: compiles without ort dependency. The kokoro module is excluded by cfg.

- [ ] **Step 4: Commit**

```bash
git add crates/virelai_voice/src/kokoro.rs
git commit -m "feat(voice): scaffold KokoroBackend with ONNX session, tokenizer, and inference stubs"
```

---

### Task 9: AudioEngine Voice Channel

**Files:**
- Modify: `crates/virelai_audio/src/engine.rs`

- [ ] **Step 1: Add voice playback fields and methods to AudioEngine**

Extend the `AudioEngine` struct to support a separate voice channel:

```rust
use std::io::Cursor;

pub struct AudioEngine {
    manager: Option<AudioManager<DefaultBackend>>,
    current_music: Option<StaticSoundHandle>,
    current_voice: Option<StaticSoundHandle>,
}
```

Update the constructor to initialize `current_voice: None`.

Add the following methods:

```rust
impl AudioEngine {
    // ... existing methods ...

    /// Play voice audio from in-memory bytes (raw PCM f32 or WAV).
    /// For PCM f32: audio_data contains raw f32 samples (little-endian),
    ///   caller must also provide the sample_rate.
    /// For WAV: audio_data contains a complete WAV file with header.
    ///
    /// The format parameter determines how to interpret the bytes.
    /// For simplicity in Phase 11, we wrap raw PCM into a WAV header
    /// before passing to kira's StaticSoundData.
    pub fn play_voice_audio(
        &mut self,
        audio_data: &[u8],
        sample_rate: u32,
        is_pcm_f32: bool,
    ) -> VirelaiResult<()> {
        if self.manager.is_none() {
            return Ok(());
        }
        self.stop_voice();

        let wav_data = if is_pcm_f32 {
            Self::pcm_f32_to_wav(audio_data, sample_rate)?
        } else {
            audio_data.to_vec()
        };

        let manager = self.manager.as_mut().unwrap();
        let cursor = Cursor::new(wav_data);
        let sound_data = StaticSoundData::from_cursor(cursor)
            .map_err(|e| VirelaiError::Audio(format!("Failed to decode voice audio: {e}")))?;
        let handle = manager.play(sound_data)
            .map_err(|e| VirelaiError::Audio(format!("Failed to play voice audio: {e}")))?;
        self.current_voice = Some(handle);
        log::debug!("Playing voice audio ({} bytes, {}Hz)", audio_data.len(), sample_rate);
        Ok(())
    }

    /// Play a pre-recorded voice file from disk.
    pub fn play_voice_file(&mut self, path: &Path) -> VirelaiResult<()> {
        if self.manager.is_none() {
            return Ok(());
        }
        self.stop_voice();

        let manager = self.manager.as_mut().unwrap();
        let sound_data = StaticSoundData::from_file(path)
            .map_err(|e| VirelaiError::Audio(format!("Failed to load voice file {}: {e}", path.display())))?;
        let handle = manager.play(sound_data)
            .map_err(|e| VirelaiError::Audio(format!("Failed to play voice: {e}")))?;
        self.current_voice = Some(handle);
        log::info!("Playing voice file: {}", path.display());
        Ok(())
    }

    /// Stop the current voice playback (e.g., when player clicks to advance dialog).
    pub fn stop_voice(&mut self) {
        if let Some(mut handle) = self.current_voice.take() {
            handle.stop(Tween::default());
        }
    }

    /// Whether voice audio is currently playing.
    pub fn is_voice_playing(&self) -> bool {
        self.current_voice.is_some()
    }

    /// Set voice volume (0.0 to 1.0). Independent from music volume.
    pub fn set_voice_volume(&mut self, volume: f32) {
        if let Some(ref mut handle) = self.current_voice {
            handle.set_volume(volume as f64, Tween::default());
        }
    }

    /// Convert raw PCM f32 samples to a WAV byte buffer.
    /// This allows kira to decode it via StaticSoundData::from_cursor().
    fn pcm_f32_to_wav(pcm_data: &[u8], sample_rate: u32) -> VirelaiResult<Vec<u8>> {
        let num_samples = pcm_data.len() / 4; // 4 bytes per f32
        let data_size = pcm_data.len() as u32;
        let file_size = 36 + data_size;

        let mut wav = Vec::with_capacity(44 + pcm_data.len());
        // RIFF header
        wav.extend_from_slice(b"RIFF");
        wav.extend_from_slice(&file_size.to_le_bytes());
        wav.extend_from_slice(b"WAVE");
        // fmt chunk
        wav.extend_from_slice(b"fmt ");
        wav.extend_from_slice(&16u32.to_le_bytes()); // chunk size
        wav.extend_from_slice(&3u16.to_le_bytes());  // format = IEEE float
        wav.extend_from_slice(&1u16.to_le_bytes());  // channels = 1
        wav.extend_from_slice(&sample_rate.to_le_bytes());
        wav.extend_from_slice(&(sample_rate * 4).to_le_bytes()); // byte rate
        wav.extend_from_slice(&4u16.to_le_bytes());  // block align
        wav.extend_from_slice(&32u16.to_le_bytes()); // bits per sample
        // data chunk
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&data_size.to_le_bytes());
        wav.extend_from_slice(pcm_data);

        Ok(wav)
    }
}
```

Note on kira tracks: In a more advanced implementation, voice and music would play on separate kira `Track`s with independent volume controls and optional music ducking. For Phase 11, they share the main output but are controlled by separate `StaticSoundHandle`s. The `set_voice_volume()` method adjusts the voice handle's volume directly. Implementing separate kira tracks is a straightforward follow-up.

- [ ] **Step 2: Verify compilation**

Run: `cargo check -p virelai_audio`

- [ ] **Step 3: Commit**

```bash
git add crates/virelai_audio/src/engine.rs
git commit -m "feat(audio): extend AudioEngine with voice channel (play, stop, volume)"
```

---

### Task 10: CLI Voice Commands

**Files:**
- Modify: `src/main.rs`

- [ ] **Step 1: Add Voice subcommand to Commands enum**

Add to the `Commands` enum in `src/main.rs`:

```rust
    /// Voice synthesis management
    Voice {
        #[command(subcommand)]
        action: VoiceAction,
    },
```

Define the `VoiceAction` enum:

```rust
#[derive(Subcommand)]
enum VoiceAction {
    /// Download and set up the Kokoro TTS model
    Setup,
    /// List available voices for the configured provider
    List {
        /// Path to project.toml
        #[arg(long)]
        project: Option<String>,
    },
    /// Synthesize and play a test phrase
    Test {
        /// Path to project.toml
        #[arg(long)]
        project: Option<String>,
        /// Voice ID to test (overrides default)
        #[arg(long)]
        voice: Option<String>,
        /// Text to synthesize
        #[arg(long, default_value = "Hello, welcome to Virelai!")]
        text: String,
    },
}
```

- [ ] **Step 2: Implement voice setup command**

The `voice setup` handler:

```rust
VoiceAction::Setup => {
    let model_dir = dirs::home_dir()
        .expect("Cannot determine home directory")
        .join(".virelai")
        .join("models");
    std::fs::create_dir_all(&model_dir)
        .expect("Failed to create models directory");

    let model_path = model_dir.join("kokoro-82m.onnx");
    if model_path.exists() {
        println!("Kokoro model already installed at: {}", model_path.display());
        return;
    }

    let url = "https://huggingface.co/onnx-community/Kokoro-82M-v1.0-ONNX/resolve/main/kokoro-v1.0-fp16.onnx";
    println!("Downloading Kokoro 82M model (~150MB)...");
    println!("From: {}", url);

    let client = reqwest::blocking::Client::new();
    let response = client.get(url).send().expect("Failed to download model");
    if !response.status().is_success() {
        eprintln!("Download failed: HTTP {}", response.status());
        eprintln!("Manual download: visit {} and save to {}", url, model_path.display());
        std::process::exit(1);
    }

    let bytes = response.bytes().expect("Failed to read response body");
    std::fs::write(&model_path, &bytes).expect("Failed to write model file");
    println!("Kokoro TTS model installed at: {}", model_path.display());
    println!("Model size: {:.1} MB", bytes.len() as f64 / 1_048_576.0);
}
```

Note: For a production implementation, add a progress bar using `indicatif` or manual byte-counting with `response.copy_to()`. For Phase 11, a simple blocking download is sufficient. The implementer should verify the download URL is still valid at implementation time.

- [ ] **Step 3: Implement voice list command**

```rust
VoiceAction::List { project } => {
    let config = load_project_config(project.as_deref());
    // Instantiate backend based on config.voice.provider
    let voices = match config.voice.provider.as_str() {
        "kokoro" => {
            #[cfg(feature = "kokoro")]
            {
                let model_path = expand_tilde(&config.voice.kokoro.model_path);
                match virelai_voice::kokoro::KokoroBackend::new(
                    &model_path,
                    &PathBuf::new(),
                ) {
                    Ok(backend) => backend.available_voices(),
                    Err(e) => {
                        eprintln!("Failed to load Kokoro backend: {}", e);
                        eprintln!("Run 'virelai voice setup' first.");
                        std::process::exit(1);
                    }
                }
            }
            #[cfg(not(feature = "kokoro"))]
            {
                eprintln!("Kokoro feature not enabled. Rebuild with --features kokoro");
                std::process::exit(1);
            }
        }
        "openai" | "elevenlabs" => {
            let provider = if config.voice.provider == "openai" {
                virelai_voice::http_tts::TTSProvider::OpenAI
            } else {
                virelai_voice::http_tts::TTSProvider::ElevenLabs
            };
            let backend = virelai_voice::http_tts::HttpTTSBackend::new(
                provider,
                config.voice.api.base_url.clone(),
                resolve_api_key(&config.voice.api.api_key_env),
                config.voice.api.model.clone(),
                config.voice.timeout_secs,
            );
            backend.available_voices()
        }
        other => {
            eprintln!("Unknown voice provider: {}", other);
            std::process::exit(1);
        }
    };

    println!("{:<20} {:<35} {}", "ID", "Name", "Language");
    println!("{}", "-".repeat(65));
    for voice in &voices {
        println!("{:<20} {:<35} {}", voice.id, voice.name, voice.language);
    }
    println!("\n{} voices available.", voices.len());
}
```

Helper `expand_tilde()` resolves `~` in paths to the user's home directory using `dirs::home_dir()`. Helper `resolve_api_key()` reads the env var named by `api_key_env`.

- [ ] **Step 4: Implement voice test command**

```rust
VoiceAction::Test { project, voice, text } => {
    let config = load_project_config(project.as_deref());
    let voice_id = voice.unwrap_or_else(|| config.voice.default_voice.clone());

    println!("Synthesizing: \"{}\"", text);
    println!("Voice: {}", voice_id);

    let request = virelai_voice::backend::TTSRequest {
        text: text.clone(),
        voice_id: voice_id.clone(),
        pitch: 1.0,
        speed: 1.0,
        clone_sample: None,
    };

    // Construct backend and synthesize (same logic as voice list for backend selection)
    // ... (select backend based on config.voice.provider)

    let result = backend.synthesize(request).unwrap_or_else(|e| {
        eprintln!("Synthesis failed: {}", e);
        std::process::exit(1);
    });

    // Play via AudioEngine
    let mut audio = virelai_audio::AudioEngine::new().expect("Failed to init audio");
    let is_pcm = result.format == virelai_voice::backend::AudioFormat::PcmF32;
    audio.play_voice_audio(&result.audio_data, result.sample_rate, is_pcm)
        .expect("Failed to play voice audio");

    println!("Playing... (press Ctrl+C to stop)");
    // Wait for playback to finish
    std::thread::sleep(std::time::Duration::from_millis(
        (result.audio_data.len() as u64 * 1000) / (result.sample_rate as u64 * 4)
            + 500 // buffer
    ));
}
```

- [ ] **Step 5: Verify compilation**

Run: `cargo check`

- [ ] **Step 6: Commit**

```bash
git add src/main.rs
git commit -m "feat(cli): add 'virelai voice setup/list/test' commands"
```

---

### Task 11: Test Data

**Files:**
- Modify: `test_project/dialogs/innkeeper.toml`
- Modify: `test_project/project.toml`
- Create: `test_project/audio/voices/.gitkeep`

- [ ] **Step 1: Add [voice_profile] to innkeeper dialog**

Append to `test_project/dialogs/innkeeper.toml` (after the `[ai_profile]` section, before `[[nodes]]`):

```toml
[voice_profile]
voice_id = "am_michael"
pitch = 0.95
speed = 0.9
```

- [ ] **Step 2: Add voice_file to a test dialog node**

Add `voice_file` to the greeting node:

```toml
[[nodes]]
id = "greeting"
type = "say"
text = "Welcome to the tavern, stranger!"
voice_file = "audio/voices/innkeeper_greeting.wav"
next = "greeting_choices"
sets = []
```

This demonstrates pre-recorded voice override. The actual .wav file does not need to exist for parsing tests (the engine handles missing files gracefully).

- [ ] **Step 3: Add [voice] section to project.toml**

Add to `test_project/project.toml`:

```toml
[voice]
enabled = true
provider = "kokoro"
timeout_secs = 10
default_voice = "af_bella"

[voice.kokoro]
model_path = "~/.virelai/models/kokoro-82m.onnx"

[voice.fallback]
enabled = true
provider = "openai"
```

- [ ] **Step 4: Create voices directory**

```bash
mkdir -p test_project/audio/voices
touch test_project/audio/voices/.gitkeep
```

- [ ] **Step 5: Verify existing tests still pass**

Run: `cargo test --workspace`
Expected: all tests pass. The new TOML sections use `#[serde(default)]` so they are backward compatible.

- [ ] **Step 6: Commit**

```bash
git add test_project/
git commit -m "feat: add voice profile, voice_file, and voice config to test project data"
```

---

### Task 12: Game Loop Voice Integration

**Files:**
- Modify: `src/main.rs`

This task adds the background voice synthesis thread and integrates voice playback into the dialog display flow. It follows the same pattern as the AI generation thread (mpsc channels, background worker).

- [ ] **Step 1: Define VoiceSynthRequest and VoiceSynthResponse**

Add to `src/main.rs` (or a dedicated module):

```rust
/// Request sent from the main thread to the voice synthesis thread.
struct VoiceSynthRequest {
    node_id: String,
    text: String,
    voice_id: String,
    pitch: f32,
    speed: f32,
    clone_sample: Option<std::path::PathBuf>,
}

/// Response sent from the voice thread back to the main thread.
struct VoiceSynthResponse {
    node_id: String,
    result: Result<virelai_voice::backend::TTSResult, virelai_voice::backend::TTSError>,
}
```

- [ ] **Step 2: Spawn voice synthesis thread**

During app initialization (after loading project config), if `voice_config.enabled`:

```rust
let (voice_tx, voice_rx_thread) = mpsc::channel::<VoiceSynthRequest>();
let (voice_resp_tx, voice_resp_rx) = mpsc::channel::<VoiceSynthResponse>();

// Clone config values needed by the thread
let voice_config = config.voice.clone();

std::thread::Builder::new()
    .name("voice-synth".to_string())
    .spawn(move || {
        // Construct primary backend
        let primary_backend = create_tts_backend(&voice_config);
        // Construct fallback backend (if configured)
        let fallback_backend = voice_config.fallback.as_ref()
            .filter(|f| f.enabled)
            .and_then(|f| create_fallback_backend(&voice_config, f));

        for request in voice_rx_thread {
            let tts_request = virelai_voice::backend::TTSRequest {
                text: request.text,
                voice_id: request.voice_id,
                pitch: request.pitch,
                speed: request.speed,
                clone_sample: request.clone_sample,
            };

            // Try primary
            let result = match &primary_backend {
                Some(backend) => backend.synthesize(tts_request.clone()),
                None => Err(virelai_voice::backend::TTSError::Disabled),
            };

            // Try fallback if primary failed
            let result = match result {
                Ok(r) => Ok(r),
                Err(primary_err) => {
                    log::warn!("Primary TTS failed: {}, trying fallback", primary_err);
                    match &fallback_backend {
                        Some(backend) => backend.synthesize(tts_request),
                        None => Err(primary_err),
                    }
                }
            };

            let _ = voice_resp_tx.send(VoiceSynthResponse {
                node_id: request.node_id,
                result,
            });
        }
        log::info!("Voice synthesis thread shutting down");
    })
    .expect("Failed to spawn voice thread");
```

Store `voice_tx` and `voice_resp_rx` in the App struct.

- [ ] **Step 3: Integrate with dialog display flow**

When a dialog node is displayed, determine the voice source using the priority chain:

```rust
// In the dialog display logic, after setting current dialog text:
fn handle_dialog_node_voice(
    node: &DialogNode,
    dialog_file: &DialogFile,
    voice_config: &VoiceConfig,
    voice_tx: &mpsc::Sender<VoiceSynthRequest>,
    audio_engine: &mut AudioEngine,
    event_bus: &mut EventBus,
    project_root: &Path,
) {
    // Priority 1: Pre-recorded voice file
    if let Some(ref voice_file) = node.voice_file {
        let path = project_root.join(voice_file);
        if path.exists() {
            if let Err(e) = audio_engine.play_voice_file(&path) {
                log::warn!("Failed to play voice file {}: {}", path.display(), e);
            }
            return;
        }
        log::warn!("Voice file not found: {}, falling back to TTS", path.display());
    }

    // Priority 2: TTS synthesis
    if !voice_config.enabled {
        return; // text-only
    }

    let text = match &node.text {
        Some(t) => t.clone(),
        None => return, // no text to synthesize
    };

    let (voice_id, pitch, speed, clone_sample) = if let Some(ref profile) = dialog_file.voice_profile {
        (
            profile.voice_id.clone(),
            profile.pitch,
            profile.speed,
            profile.clone_sample.as_ref().map(|s| project_root.join(s)),
        )
    } else {
        (voice_config.default_voice.clone(), 1.0, 1.0, None)
    };

    event_bus.emit(EngineEvent::VoiceSynthStarted { node_id: node.id.clone() });

    let _ = voice_tx.send(VoiceSynthRequest {
        node_id: node.id.clone(),
        text,
        voice_id,
        pitch,
        speed,
        clone_sample,
    });
}
```

- [ ] **Step 4: Poll for voice synthesis responses in the game loop**

In the per-frame update:

```rust
// Check for voice synthesis responses
if let Some(ref voice_resp_rx) = self.voice_response_rx {
    while let Ok(response) = voice_resp_rx.try_recv() {
        match response.result {
            Ok(tts_result) => {
                let is_pcm = tts_result.format == virelai_voice::backend::AudioFormat::PcmF32;
                if let Err(e) = self.audio_engine.play_voice_audio(
                    &tts_result.audio_data,
                    tts_result.sample_rate,
                    is_pcm,
                ) {
                    log::warn!("Failed to play synthesized voice: {}", e);
                }
                self.current_visemes = tts_result.visemes;
                self.voice_playback_start = Some(Instant::now());
                self.event_bus.emit(EngineEvent::VoiceSynthCompleted {
                    node_id: response.node_id,
                });
            }
            Err(e) => {
                log::warn!("Voice synthesis failed for node '{}': {}", response.node_id, e);
                self.event_bus.emit(EngineEvent::VoiceSynthFailed {
                    node_id: response.node_id,
                    reason: e.to_string(),
                });
            }
        }
    }
}
```

- [ ] **Step 5: Stop voice on dialog advance**

When the player clicks to advance dialog (or presses a key to skip):

```rust
// In the input handler for dialog advance:
self.audio_engine.stop_voice();
self.current_visemes = None;
self.voice_playback_start = None;
```

- [ ] **Step 6: Add new App fields**

```rust
// Add to the App struct:
voice_request_tx: Option<mpsc::Sender<VoiceSynthRequest>>,
voice_response_rx: Option<mpsc::Receiver<VoiceSynthResponse>>,
current_visemes: Option<virelai_voice::viseme::VisemeData>,
voice_playback_start: Option<Instant>,
```

- [ ] **Step 7: Verify compilation**

Run: `cargo check`

- [ ] **Step 8: Commit**

```bash
git add src/main.rs
git commit -m "feat: integrate background voice synthesis thread with dialog display and fallback chain"
```

---

### Task 13: Fallback Chain

**Files:**
- Modify: `src/main.rs` (voice thread logic from Task 12)

This task refines the fallback logic already scaffolded in Task 12. It is primarily about ensuring correct behavior and logging.

- [ ] **Step 1: Implement create_tts_backend and create_fallback_backend helpers**

```rust
/// Create the primary TTS backend based on VoiceConfig.
fn create_tts_backend(
    config: &VoiceConfig,
) -> Option<Box<dyn virelai_voice::backend::TTSBackend>> {
    match config.provider.as_str() {
        "kokoro" => {
            #[cfg(feature = "kokoro")]
            {
                let model_path = expand_tilde(&config.kokoro.model_path);
                match virelai_voice::kokoro::KokoroBackend::new(
                    &model_path,
                    &std::path::PathBuf::new(),
                ) {
                    Ok(backend) => {
                        log::info!("Kokoro TTS backend initialized");
                        Some(Box::new(backend))
                    }
                    Err(e) => {
                        log::warn!("Failed to initialize Kokoro backend: {} -- voice synthesis disabled", e);
                        None
                    }
                }
            }
            #[cfg(not(feature = "kokoro"))]
            {
                log::warn!("Kokoro feature not compiled in -- voice synthesis disabled");
                None
            }
        }
        "openai" => {
            let api_key = resolve_api_key(&config.api.api_key_env);
            let backend = virelai_voice::http_tts::HttpTTSBackend::new(
                virelai_voice::http_tts::TTSProvider::OpenAI,
                config.api.base_url.clone(),
                api_key,
                config.api.model.clone(),
                config.timeout_secs,
            );
            log::info!("OpenAI TTS backend initialized");
            Some(Box::new(backend))
        }
        "elevenlabs" => {
            let api_key = resolve_api_key(&config.api.api_key_env);
            let backend = virelai_voice::http_tts::HttpTTSBackend::new(
                virelai_voice::http_tts::TTSProvider::ElevenLabs,
                config.api.base_url.clone(),
                api_key,
                config.api.model.clone(),
                config.timeout_secs,
            );
            log::info!("ElevenLabs TTS backend initialized");
            Some(Box::new(backend))
        }
        other => {
            log::warn!("Unknown voice provider '{}' -- voice synthesis disabled", other);
            None
        }
    }
}

/// Create the fallback TTS backend.
fn create_fallback_backend(
    config: &VoiceConfig,
    fallback: &VoiceFallbackConfig,
) -> Option<Box<dyn virelai_voice::backend::TTSBackend>> {
    // Build a temporary VoiceConfig with the fallback provider
    // to reuse create_tts_backend logic
    let mut fallback_config = config.clone();
    fallback_config.provider = fallback.provider.clone();
    log::info!("Initializing fallback TTS provider: {}", fallback.provider);
    create_tts_backend(&fallback_config)
}
```

- [ ] **Step 2: Verify logging at each fallback stage**

The voice thread (Task 12, Step 2) already logs:
- Primary failure: `log::warn!("Primary TTS failed: {}, trying fallback", primary_err)`
- Fallback success: implicitly (no extra log needed, response is Ok)
- Fallback failure: the error propagates to the main thread which logs via `VoiceSynthFailed` event

Verify these log messages appear correctly when:
1. Primary succeeds -- no fallback logs
2. Primary fails, fallback succeeds -- one warning
3. Both fail -- warning + VoiceSynthFailed event

- [ ] **Step 3: Ensure dialog never blocks on voice**

Verify in the dialog flow:
- Text displays immediately when a dialog node is reached
- Voice synthesis is asynchronous (sent to voice thread)
- If voice thread is slow or fails, dialog is fully usable
- Player can advance dialog at any time (stop_voice() called)

- [ ] **Step 4: Commit**

```bash
git add src/main.rs
git commit -m "feat: implement TTS fallback chain with per-stage logging and graceful degradation"
```

---

### Task 14: Options Menu Voice Volume

**Files:**
- Modify: `src/main.rs` (options menu rendering)

- [ ] **Step 1: Add voice volume slider to Audio tab**

In the options menu rendering code (the Audio tab section), add a voice volume slider alongside the existing music_volume and sfx_volume sliders:

```rust
// In the options menu Audio tab rendering:
// After the sfx_volume slider:
{
    let voice_vol = self.resolved_settings.voice_volume();
    // Render "Voice Volume" label and slider (same style as music/sfx sliders)
    // On change:
    self.resolved_settings.set_voice_volume(new_vol);
    self.audio_engine.set_voice_volume(new_vol as f32 / 100.0);
}
```

The exact rendering code depends on the options menu implementation (bitmap font text boxes and highlight rectangles). Follow the same pattern as the existing music_volume and sfx_volume sliders.

- [ ] **Step 2: Persist voice_volume in PlayerSettings**

The `ResolvedSettings::to_player_settings()` method (updated in Task 3) already includes `voice_volume`. When the player saves settings, voice_volume is written to `settings.toml`:

```toml
[audio]
music_volume = 80
sfx_volume = 100
voice_volume = 90
```

- [ ] **Step 3: Apply voice_volume on startup**

During audio engine initialization, after loading player settings:

```rust
let voice_vol = resolved_settings.voice_volume() as f32 / 100.0;
// Voice volume is applied when voice audio starts playing.
// Store it for use when play_voice_audio is called.
```

- [ ] **Step 4: Verify compilation**

Run: `cargo check`

- [ ] **Step 5: Commit**

```bash
git add src/main.rs
git commit -m "feat: add voice volume slider to options menu Audio tab"
```

---

### Task 15: Editor Voice Profile Inspector

**Files:**
- Modify: `crates/virelai_editor/src/panels/inspector.rs` (or equivalent editor panel)

- [ ] **Step 1: Add voice_profile fields to the dialog/hotspot inspector panel**

In the editor's inspector panel (egui-based), when a dialog file is selected, show the voice profile fields:

```rust
// In the inspector panel, after AI profile section:
if let Some(ref voice_profile) = dialog_file.voice_profile {
    ui.separator();
    ui.heading("Voice Profile");

    ui.horizontal(|ui| {
        ui.label("Voice ID:");
        // Dropdown or text input for voice_id
        // Populate from known Kokoro voices if available
        ui.text_edit_singleline(&mut voice_id_str);
    });

    ui.horizontal(|ui| {
        ui.label("Pitch:");
        ui.add(egui::Slider::new(&mut pitch, 0.5..=2.0).text("x"));
    });

    ui.horizontal(|ui| {
        ui.label("Speed:");
        ui.add(egui::Slider::new(&mut speed, 0.5..=2.0).text("x"));
    });

    // Clone sample -- reserved, show note
    ui.horizontal(|ui| {
        ui.label("Clone Sample:");
        ui.colored_label(egui::Color32::GRAY, "(voice cloning not yet supported)");
    });
}
```

The editor does not need to synthesize voice -- it only edits the TOML data. Voice testing is done via the CLI `virelai voice test` command.

- [ ] **Step 2: Add voice_file field to dialog node inspector**

When inspecting a specific dialog node:

```rust
ui.horizontal(|ui| {
    ui.label("Voice File:");
    if let Some(ref mut voice_file) = node.voice_file {
        ui.text_edit_singleline(voice_file);
    } else {
        if ui.button("Add voice file").clicked() {
            node.voice_file = Some(String::new());
        }
    }
});
```

- [ ] **Step 3: Verify compilation**

Run: `cargo check -p virelai_editor`

- [ ] **Step 4: Commit**

```bash
git add crates/virelai_editor/
git commit -m "feat(editor): add voice profile and voice_file fields to dialog inspector"
```

---

### Task 16: Final Verification + README Update

**Files:**
- Modify: `README.md`

- [ ] **Step 1: Run full test suite**

```bash
cargo test --workspace
```

Expected: all tests pass (existing + new viseme/voice_profile tests).

- [ ] **Step 2: Run clippy**

```bash
cargo clippy --workspace -- -D warnings
```

Fix any warnings. Common ones to watch for:
- Unused imports from new modules
- Missing `Clone` on TTSRequest (needed for fallback retry)
- Dead code in stub functions (kokoro.rs TODOs)

For the kokoro.rs stub functions that return `Err(...)` and have unused parameters, add `#[allow(unused)]` or prefix params with `_`.

- [ ] **Step 3: Update README**

Add a "Voice & TTS" section to `README.md` under the features list:

```markdown
### Voice & TTS (Phase 11)

- **Local TTS:** Kokoro 82M via ONNX Runtime for real-time voice synthesis on CPU
- **API Fallback:** OpenAI TTS and ElevenLabs HTTP APIs
- **Per-character voices:** Voice profiles in dialog TOML with voice ID, pitch, and speed
- **Pre-recorded audio:** Override TTS with professional voice acting per dialog node
- **Viseme pipeline:** Phoneme-to-viseme timing data for future lip-sync rendering
- **Background synthesis:** Non-blocking voice generation on a dedicated thread
- **Fallback chain:** Kokoro -> API TTS -> text-only, never blocks dialog progression
- **CLI tools:** `virelai voice setup`, `virelai voice list`, `virelai voice test`
```

- [ ] **Step 4: Manual testing checklist**

Verify the following manually (where possible -- some require the Kokoro model):

- [ ] `virelai voice setup` -- downloads model to `~/.virelai/models/` (or reports already installed)
- [ ] `virelai voice list` -- prints available voices in table format
- [ ] `virelai voice test` -- synthesizes and plays test phrase (requires working backend)
- [ ] Dialog with `[voice_profile]` -- TTS plays during dialog display
- [ ] Dialog with `voice_file` -- pre-recorded audio plays instead of TTS
- [ ] Fallback: remove/rename model file -- API TTS takes over
- [ ] Fallback: disable all providers -- text-only, no errors
- [ ] Options menu voice volume slider -- adjusts voice independently from music
- [ ] Editor shows voice profile fields in inspector
- [ ] `cargo test --workspace` -- all tests pass
- [ ] `cargo clippy --workspace -- -D warnings` -- no warnings

- [ ] **Step 5: Commit**

```bash
git add README.md
git commit -m "docs: update README for Phase 11 -- Voice & TTS"
```
