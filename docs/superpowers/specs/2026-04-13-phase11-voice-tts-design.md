# Phase 11: Voice & TTS — Design Specification

**Date:** 2026-04-13
**Status:** Draft
**Depends on:** Phase 6 (AI Dialog), Phase 3 (Audio)

## Overview

Phase 11 adds voice synthesis and playback to the Virelai engine. A new `virelai_voice` crate provides a `TTSBackend` trait with two implementations: Kokoro (local ONNX inference, preferred) and HTTP API (OpenAI TTS / ElevenLabs, fallback). Per-character voice profiles define voice ID, pitch, speed, and optional voice cloning from a sample. Viseme timing data is generated for future lip-sync rendering. Pre-recorded voice files can override TTS for specific dialog nodes.

**Milestone:** Kokoro 82M runs locally via ONNX Runtime for real-time voice synthesis on CPU. Per-character voice profiles with 26+ built-in voices, pitch/speed style parameters, and optional voice cloning from audio samples. HTTP TTS API fallback (OpenAI, ElevenLabs). Pre-recorded voice file support per dialog node. Viseme timing data generated from phoneme alignment. AudioEngine extended with voice channel. Background synthesis thread with fallback chain. `virelai voice setup/list/test` CLI commands.

**Local TTS model:** [Kokoro 82M](https://huggingface.co/onnx-community/Kokoro-82M-v1.0-ONNX) — 82 million parameters, 96× real-time on GPU, 10-20× on CPU. [Rust crates exist](https://crates.io/crates/kokoroxide) (`kokoroxide`, `tts-rs`). ONNX inference via `ort` crate. 26 voices across 9 languages. Streaming synthesis support.

**Fallback chain:** Local Kokoro → API TTS → text-only. Each level degrades gracefully.

---

## 1. virelai_voice Crate Architecture

**New crate** with five modules:

- `backend.rs` — `TTSBackend` trait, `TTSRequest`, `TTSResult`, `TTSError`, `VoiceInfo`
- `kokoro.rs` — `KokoroBackend` implementing TTSBackend via ONNX inference
- `http_tts.rs` — `HttpTTSBackend` for API-based TTS (OpenAI, ElevenLabs)
- `voice_profile.rs` — `VoiceProfile` struct with voice_id, pitch, speed, clone_sample
- `viseme.rs` — `VisemeData`, `VisemeEvent`, `Viseme` enum for lip-sync timing

### TTSBackend Trait

```
trait TTSBackend: Send {
    fn synthesize(&self, request: TTSRequest) -> Result<TTSResult, TTSError>;
    fn available_voices(&self) -> Vec<VoiceInfo>;
}
```

The voice thread owns the backend exclusively (`Send` bound, not `Send + Sync`). CLI commands (`voice list`, `voice test`) construct their own backend instance — they do not share the game loop's instance.

### TTSRequest

```
TTSRequest {
    text: String,
    voice_id: String,
    pitch: f32,                     // multiplier, 1.0 = normal
    speed: f32,                     // multiplier, 1.0 = normal
    clone_sample: Option<PathBuf>,  // reference audio for voice cloning
}
```

### TTSResult

```
TTSResult {
    audio_data: Vec<u8>,                // raw audio bytes
    format: AudioFormat,                // how to interpret the bytes
    sample_rate: u32,                   // e.g., 24000
    visemes: Option<Vec<VisemeEvent>>,  // lip-sync data if available
}

enum AudioFormat {
    PcmF32,   // raw f32 samples (Kokoro output)
    Wav,      // WAV with header (HTTP API output, pre-recorded files)
}
```

The `AudioEngine.play_voice_audio()` method checks the format to decode correctly. Kokoro outputs raw f32 PCM; HTTP APIs are configured to return WAV.

### TTSError

```
enum TTSError {
    ModelNotFound(String),
    SynthesisFailed(String),
    NetworkError(String),
    Timeout,
    Disabled,
    CloneFailed(String),
}
```

### VoiceInfo

```
VoiceInfo {
    id: String,       // e.g., "af_bella"
    name: String,     // e.g., "Bella (American Female)"
    language: String,  // e.g., "en-us"
}
```

### Dependencies

```toml
[dependencies]
virelai_core.workspace = true
ort = "2"                    # ONNX Runtime bindings
reqwest.workspace = true     # for HTTP TTS
serde.workspace = true
serde_json.workspace = true
log.workspace = true
```

The crate does NOT depend on `virelai_audio` — it produces raw audio bytes. The game loop feeds those bytes to the audio engine.

---

## 2. Kokoro Local Backend

### KokoroBackend

```
KokoroBackend {
    session: ort::Session,       // ONNX model loaded once
    voices_dir: PathBuf,         // voice config/embedding files
    embedding_cache: HashMap<String, Vec<f32>>,  // cached voice embeddings
}
```

### Initialization

`KokoroBackend::new(model_path: &Path, voices_dir: &Path) -> Result<Self, TTSError>`

- Loads the ONNX model file into an `ort::Session`
- Model file expected at `~/.virelai/models/kokoro-82m.onnx` or project-local path
- If model not found → `TTSError::ModelNotFound`

### Synthesis Flow

1. Receive `TTSRequest` with text + voice_id + style params
2. Tokenize text into phonemes (Kokoro's built-in phonemizer)
3. Load or cache voice embedding for the voice_id
4. Build input tensors (phoneme IDs + voice embedding)
5. Run ONNX inference → audio waveform tensor
6. Apply pitch/speed modifications post-synthesis
7. Extract viseme timing from phoneme alignment (phonemes → viseme lookup table)
8. Return `TTSResult` with audio bytes + viseme data

### Voice Cloning (Deferred)

Kokoro 82M is a multi-speaker model with fixed built-in voices — it does NOT support arbitrary voice cloning from audio samples. The `clone_sample` field in `VoiceProfile` is **reserved for future use** when a separate speaker embedding model (e.g., ECAPA-TDNN, Resemblyzer) is integrated. For Phase 11:

- If `clone_sample` is set in a voice profile → log a warning: "Voice cloning not yet supported, using base voice_id"
- Use the `voice_id` built-in voice instead
- The field exists in the data format so dialog files are forward-compatible

True voice cloning requires loading a separate speaker encoder model alongside Kokoro. This can be added in a future update without changing the dialog TOML format.

### Model Distribution

- Models NOT bundled in the game binary (too large: 80-300MB depending on precision)
- `virelai voice setup` downloads the model to `~/.virelai/models/`
- Or: developer places model in project's `audio/models/` directory
- project.toml `[voice]` section specifies model path
- If model not found at runtime → fallback to API TTS or text-only

### Performance

Kokoro 82M on CPU: ~1 second of audio in ~10-50ms (10-20× real-time on modern CPU). A typical dialog line (2-3 seconds of speech) synthesizes in well under 200ms. Fast enough for real-time — synthesis happens on a background thread while text displays immediately.

---

## 3. HTTP TTS Backend

### HttpTTSBackend

```
HttpTTSBackend {
    provider: TTSProvider,
    base_url: String,
    api_key: Option<String>,
    model: String,
    client: reqwest::blocking::Client,
}

enum TTSProvider { OpenAI, ElevenLabs }
```

### OpenAI TTS

POST to `{base_url}/audio/speech`:
```json
{
  "model": "tts-1",
  "input": "text to speak",
  "voice": "alloy",
  "speed": 1.0,
  "response_format": "wav"
}
```
Returns raw audio bytes.

### ElevenLabs

POST to `{base_url}/text-to-speech/{voice_id}`:
```json
{
  "text": "text to speak",
  "model_id": "eleven_turbo_v2_5",
  "voice_settings": {
    "stability": 0.5,
    "similarity_boost": 0.75
  }
}
```
Returns audio bytes.

Both follow the same pattern as `virelai_ai::HttpBackend`. The `TTSProvider` enum selects request format.

**No viseme data from HTTP backends** — API providers don't return phoneme timing. Visemes are only available from the local Kokoro backend.

---

## 4. Voice Profiles & Dialog Integration

### VoiceProfile

```
VoiceProfile {
    voice_id: String,                  // built-in voice name, default "af_bella"
    pitch: f32,                        // default 1.0
    speed: f32,                        // default 1.0
    clone_sample: Option<String>,      // path to reference audio for cloning
}
```

### Dialog TOML Extension

```toml
[meta]
character_id = "innkeeper"

[ai_profile]
personality = "Grizzled innkeeper"
speech_style = "Direct, occasional dialect"

[voice_profile]
voice_id = "am_michael"
pitch = 0.95
speed = 0.9
clone_sample = "audio/voices/innkeeper_sample.wav"
```

Added to `DialogFile` as `voice_profile: Option<VoiceProfile>` with `#[serde(default)]`. Backward compatible.

### DialogNode Extension

```rust
pub struct DialogNode {
    // ... existing fields ...
    #[serde(default)]
    pub voice_file: Option<String>,  // pre-recorded audio file path
}
```

If `voice_file` is set, the engine plays this file instead of synthesizing. Supports professional voice acting for key scenes mixed with TTS for ambient/AI dialog.

### Voice Resolution Priority

1. `voice_file` on the node → play pre-recorded audio
2. TTS enabled + voice profile exists → synthesize with character's voice
3. TTS enabled + no voice profile → synthesize with `VoiceConfig.default_voice`
4. TTS disabled or all providers fail → text-only (no audio)

### AudioEngine Extensions

New methods on `AudioEngine`:

- `play_voice_audio(audio_data: &[u8], sample_rate: u32) -> VirelaiResult<()>` — plays from in-memory bytes via kira's `StaticSoundData::from_cursor()`
- `play_voice_file(path: &Path) -> VirelaiResult<()>` — plays pre-recorded file
- `stop_voice()` — stops current voice playback (player clicks to skip)
- `is_voice_playing() -> bool`
- `set_voice_volume(volume: f32)` — independent from music volume

Voice plays on a separate kira track from music — both can play simultaneously (music ducks automatically during voice, or configurable).

---

## 5. Viseme Data Pipeline

### Viseme Enum

Standard 13-viseme set (Rhubarb / Oculus compatible):

```
enum Viseme {
    Silent,    // mouth closed
    PP,        // p, b, m
    FF,        // f, v
    TH,        // th
    DD,        // d, t, n
    KK,        // k, g
    CH,        // ch, j, sh
    SS,        // s, z
    NN,        // n, l
    RR,        // r
    AA,        // a vowel
    EE,        // e, i vowel
    OO,        // o, u vowel
}
```

### VisemeEvent

```
VisemeEvent {
    time_ms: u32,       // milliseconds from audio start
    viseme: Viseme,
    duration_ms: u32,   // how long this shape holds
}
```

### VisemeData

```
VisemeData {
    events: Vec<VisemeEvent>,
    total_duration_ms: u32,
}
```

Methods:
- `viseme_at(elapsed_ms: u32) -> Viseme` — returns the active viseme at a given time
- `is_finished(elapsed_ms: u32) -> bool`

### Generation

The Kokoro ONNX model outputs raw audio waveform — it does NOT output per-phoneme timing data. Viseme timing is estimated using a **proportional duration heuristic**:

1. The phonemizer (espeak-ng / misaki) produces a sequence of phoneme IDs before synthesis
2. After synthesis, the total audio duration is known
3. Each phoneme is assigned a proportional duration based on its type (vowels get more time, stops get less) using a standard duration table
4. Phonemes are mapped to visemes via a lookup table
5. Adjacent identical visemes are merged into single events
6. The result is an approximation — not frame-accurate, but sufficient for mouth animation

This heuristic approach is standard for real-time game TTS (used by Piper.unity and similar integrations). For higher accuracy, a forced alignment model (e.g., Montreal Forced Aligner) could be added as a post-processing step in a future phase.

HTTP TTS backends return `visemes: None` — no phoneme data available from API providers.

### Usage (Phase 11 scope)

Viseme data is stored in `App.current_visemes` and available for querying. Phase 11 does NOT render mouth shapes — the character sprite system doesn't support multi-layer sprites yet. The data pipeline is built and tested; rendering integration comes when character art is added.

The debug overlay could optionally display the current viseme as text (e.g., "Viseme: AA") for development purposes.

---

## 6. Game Loop Integration

### Background Voice Thread

Same pattern as AI generation:

```
main thread    --[VoiceSynthRequest]--> voice thread
voice thread   --[VoiceSynthResponse]--> main thread
```

```
VoiceSynthRequest {
    node_id: String,
    text: String,
    voice_profile: VoiceProfile,
}

VoiceSynthResponse {
    node_id: String,
    result: Result<TTSResult, TTSError>,
}
```

The voice thread owns the `TTSBackend`. It blocks on the receive channel, synthesizes on request, sends back audio.

### Per-Frame Flow (Dialog Active)

1. Dialog node displayed → determine voice source
2. If `voice_file` set → load and play immediately via `AudioEngine.play_voice_file()`
3. If TTS enabled → send `VoiceSynthRequest` to voice thread
4. Display text immediately (never wait for audio)
5. When `VoiceSynthResponse` received:
   - On success → `AudioEngine.play_voice_audio(data)`, store visemes
   - On error → log warning, continue text-only
6. Track `voice_playback_start: Option<Instant>` for viseme timing
7. Each frame while voice playing: `current_visemes.viseme_at(elapsed)` available
8. Player clicks to advance → `AudioEngine.stop_voice()`, clear visemes

### Fallback Chain

If the primary backend fails:
1. Try fallback backend (if configured in `[voice.fallback]`)
2. If fallback also fails → continue text-only, log warning
3. Never block dialog progression on voice synthesis

### New App Fields

```
voice_request_tx: Option<mpsc::Sender<VoiceSynthRequest>>,
voice_response_rx: Option<mpsc::Receiver<VoiceSynthResponse>>,
current_visemes: Option<VisemeData>,
voice_playback_start: Option<Instant>,
voice_config: Option<VoiceConfig>,
```

### New Events

```
VoiceSynthStarted { node_id: String },
VoiceSynthCompleted { node_id: String },
VoiceSynthFailed { node_id: String, reason: String },
```

---

## 7. VoiceConfig in project.toml

```toml
[voice]
enabled = true
provider = "kokoro"
model_path = "~/.virelai/models/kokoro-82m.onnx"
timeout_secs = 10
default_voice = "af_bella"

[voice.fallback]
enabled = true
provider = "openai"
api_base_url = "https://api.openai.com/v1"
api_key_env = "OPENAI_API_KEY"
model = "tts-1"
```

### VoiceConfig Type

Provider-specific fields are nested to avoid confusion:

```
VoiceConfig {
    enabled: bool,                          // default false
    provider: String,                       // "kokoro", "openai", "elevenlabs"
    timeout_secs: u32,                      // default 10
    default_voice: String,                  // default "af_bella"
    kokoro: KokoroConfig,                   // local model settings
    api: ApiTTSConfig,                      // HTTP API settings
    fallback: Option<VoiceFallbackConfig>,
}

KokoroConfig {
    model_path: String,   // default "~/.virelai/models/kokoro-82m.onnx"
}

ApiTTSConfig {
    base_url: String,     // default "https://api.openai.com/v1"
    api_key_env: String,  // default "OPENAI_API_KEY"
    model: String,        // default "tts-1"
}

VoiceFallbackConfig {
    enabled: bool,
    provider: String,     // uses kokoro or api settings based on this
}
```

When `provider = "kokoro"`, only `kokoro.*` settings matter. When `provider = "openai"`, only `api.*` settings matter. Both are always present with defaults, so switching providers requires only changing the `provider` field.

Added to `ProjectConfig` as `voice: VoiceConfig` with `#[serde(default)]`.

### Player Settings Extension

Add `voice_volume: Option<u32>` to `PlayerAudioSettings` (the nested `[audio]` section in settings.toml). This keeps it alongside `music_volume` and `sfx_volume` for consistent layout: `[audio] voice_volume = 80`. Changeable in options menu.

---

## 8. CLI Commands

```
virelai voice setup    # Downloads Kokoro model to ~/.virelai/models/
virelai voice list     # Lists available voices for configured provider
virelai voice test     # Synthesizes "Hello, welcome to Virelai" and plays it
```

Added as a `Voice` subcommand with sub-subcommands in the `Commands` enum.

### voice setup

1. Check if `~/.virelai/models/kokoro-82m.onnx` exists
2. If not: download from HuggingFace (ONNX model ~150MB for f16)
3. Show progress bar
4. Verify the model loads successfully
5. Print: "Kokoro TTS model installed at ~/.virelai/models/kokoro-82m.onnx"

Note: The download implementation can use `reqwest` to fetch from a known URL. For Phase 11, the URL is hardcoded. A model registry could be added later.

### voice list

Loads the configured backend and calls `available_voices()`. Prints a table of voice IDs, names, and languages.

### voice test

Synthesizes a test phrase with the default voice and plays it via `kira`. Confirms the TTS pipeline works end-to-end.

---

## 9. New Crate Dependencies

```toml
# Workspace additions:
virelai_voice = { path = "crates/virelai_voice" }
ort = "2"    # ONNX Runtime Rust bindings

# crates/virelai_voice/Cargo.toml
[dependencies]
virelai_core.workspace = true
reqwest.workspace = true
serde.workspace = true
serde_json.workspace = true
log.workspace = true

[features]
default = ["kokoro"]
kokoro = ["dep:ort"]    # Enables local Kokoro TTS (pulls in ONNX Runtime)

[dependencies.ort]
workspace = true
optional = true

[dev-dependencies]
pretty_assertions.workspace = true
```

The `kokoro` feature is default-enabled. Games that only want API TTS can disable it with `default-features = false` to avoid the ONNX Runtime dependency (~10-20MB). The `kokoro.rs` module is behind `#[cfg(feature = "kokoro")]`.

Root binary adds `virelai_voice = { workspace = true }`.

---

## 10. File Structure

```
crates/
  virelai_voice/
    Cargo.toml
    src/
      lib.rs                # Re-exports
      backend.rs            # TTSBackend trait, TTSRequest, TTSResult, TTSError
      kokoro.rs             # KokoroBackend — ONNX inference
      http_tts.rs           # HttpTTSBackend — OpenAI, ElevenLabs
      voice_profile.rs      # VoiceProfile struct
      viseme.rs             # Viseme enum, VisemeEvent, VisemeData
    tests/
      viseme_test.rs        # Viseme lookup and timing tests
      voice_profile_test.rs # Profile parsing tests
  virelai_audio/src/
    engine.rs               # Add voice channel methods
  virelai_dialog/src/
    dialog.rs               # Add voice_profile to DialogFile, voice_file to DialogNode
  virelai_project/src/
    config.rs               # Add VoiceConfig
    context.rs              # Add voice_config() accessor
    settings.rs             # Add voice_volume to PlayerSettings
  virelai_core/src/
    events.rs               # Add VoiceSynth events
src/
  main.rs                   # Voice CLI commands, voice thread, dialog voice integration
```

---

## 11. Error Handling

| Failure | Response |
|---------|----------|
| Kokoro model not found | Log warning, try fallback provider, then text-only |
| ONNX Runtime init failure | Log error, disable local TTS for session |
| Voice synthesis timeout | Use fallback, then text-only |
| API TTS network error | Try fallback, then text-only |
| Clone sample file not found | Log warning, use base voice_id instead |
| Clone embedding extraction fails | Log warning, use base voice_id |
| Pre-recorded voice_file not found | Log warning, try TTS, then text-only |
| Invalid audio format from TTS | Log error, skip voice for this node |
| Voice model download fails (setup) | Print error with manual download instructions |

---

## 12. Testing Strategy

**Unit tests (virelai_voice):**

`viseme_test.rs`:
- Viseme lookup table: phoneme → correct viseme
- VisemeData.viseme_at() returns correct viseme at different timestamps
- VisemeData.is_finished() works correctly
- Empty viseme data returns Silent

`voice_profile_test.rs`:
- Parse VoiceProfile from TOML
- Default values (pitch=1.0, speed=1.0, no clone)
- Profile with clone_sample path

`backend_test.rs`:
- TTSRequest construction
- HttpTTSBackend request body building (OpenAI format)
- HttpTTSBackend request body building (ElevenLabs format)
- Parse API response

**Integration tests (require Kokoro model — may be CI-conditional):**
- KokoroBackend::new with model file → success
- KokoroBackend::synthesize → produces audio bytes
- Visemes generated from synthesis
- Voice cloning with sample file

**Manual testing:**
- `virelai voice setup` downloads model
- `virelai voice list` shows voices
- `virelai voice test` plays audio
- Dialog with voice_profile → TTS plays during dialog
- Dialog with voice_file → pre-recorded audio plays
- Fallback: disable Kokoro → API TTS works
- Fallback: disable all → text-only gracefully
- Options menu voice volume slider works
