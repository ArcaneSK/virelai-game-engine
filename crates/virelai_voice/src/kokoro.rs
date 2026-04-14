//! Kokoro local TTS backend using ONNX Runtime inference.
//!
//! This module is behind the `kokoro` feature flag. It loads a Kokoro ONNX model
//! and runs inference locally -- no network calls required.
//!
//! **Phase 11 status**: scaffolded with TODO stubs. The ONNX session loading works,
//! but the actual inference pipeline (phonemizer, tensor construction, audio post-
//! processing) requires studying the `kokoroxide` or `tts-rs` crate to fill in the
//! exact tensor format and phoneme mapping.

use std::path::Path;
use std::sync::Mutex;

use ort::session::Session;

use crate::backend::TTSBackend;
use crate::viseme::{phoneme_to_viseme, Viseme, VisemeData, VisemeEvent};
use crate::voice_profile::{AudioFormat, TTSError, TTSRequest, TTSResult, VoiceInfo};

/// Local Kokoro TTS backend using ONNX Runtime.
///
/// Wraps an `ort::Session` for a Kokoro `.onnx` model. The session requires
/// `&mut self` for `run()`, so we use a `Mutex` to satisfy `TTSBackend: Send`
/// while keeping the synthesize signature at `&self`.
pub struct KokoroBackend {
    /// ONNX Runtime session (behind Mutex because `Session::run` needs `&mut`).
    session: Mutex<Session>,
}

impl KokoroBackend {
    /// Load a Kokoro ONNX model from disk.
    ///
    /// # Errors
    /// Returns `TTSError::ModelError` if the ONNX session cannot be created
    /// (e.g. file not found, corrupt model, ORT initialization failure).
    pub fn new(model_path: impl AsRef<Path>) -> Result<Self, TTSError> {
        let model_path = model_path.as_ref();

        let session = Session::builder()
            .map_err(|e| TTSError::ModelError(format!("failed to create session builder: {e}")))?
            .commit_from_file(model_path)
            .map_err(|e| {
                TTSError::ModelError(format!(
                    "failed to load model from '{}': {e}",
                    model_path.display()
                ))
            })?;

        Ok(Self {
            session: Mutex::new(session),
        })
    }

    /// Convert text to a sequence of placeholder phoneme IDs.
    ///
    /// TODO: Integrate a real phonemizer (e.g. `espeak-ng` bindings or a lookup
    /// table). For now this returns a stub sequence so the pipeline compiles.
    /// The Kokoro model expects phoneme IDs as `i64` values -- see the
    /// `kokoroxide` crate for the exact vocabulary mapping.
    fn text_to_phoneme_ids(_text: &str) -> Vec<i64> {
        // TODO: Replace with real text-to-phoneme conversion.
        // Kokoro uses an IPA-based phoneme set mapped to integer IDs.
        // Placeholder: return a few IDs so the tensor shape is non-empty.
        vec![0_i64; 1]
    }

    /// Map placeholder phoneme IDs back to ARPABET labels for viseme generation.
    ///
    /// TODO: Replace with real phoneme ID -> label mapping from the Kokoro vocab.
    fn phoneme_id_to_label(_id: i64) -> &'static str {
        // Placeholder -- every ID maps to silence until real vocab is wired up.
        "SIL"
    }

    /// Generate viseme timing from phoneme IDs using a proportional heuristic.
    ///
    /// Each phoneme gets an equal share of the total audio duration. A real
    /// implementation would use forced-alignment or the model's duration output.
    fn generate_visemes(phoneme_ids: &[i64], total_duration_ms: u32) -> VisemeData {
        if phoneme_ids.is_empty() {
            return VisemeData {
                events: vec![],
                total_duration_ms: 0,
            };
        }

        let per_phoneme_ms = total_duration_ms / phoneme_ids.len() as u32;
        let events: Vec<VisemeEvent> = phoneme_ids
            .iter()
            .enumerate()
            .filter_map(|(i, &id)| {
                let label = Self::phoneme_id_to_label(id);
                let viseme = phoneme_to_viseme(label);
                if viseme == Viseme::Silent {
                    return None;
                }
                Some(VisemeEvent {
                    time_ms: i as u32 * per_phoneme_ms,
                    viseme,
                    duration_ms: per_phoneme_ms,
                })
            })
            .collect();

        VisemeData {
            events,
            total_duration_ms,
        }
    }

    /// Kokoro's 26 built-in voice IDs.
    fn kokoro_voices() -> Vec<VoiceInfo> {
        let voices = [
            ("af_bella", "Bella (American Female)"),
            ("af_nicole", "Nicole (American Female)"),
            ("af_sarah", "Sarah (American Female)"),
            ("af_sky", "Sky (American Female)"),
            ("af_alloy", "Alloy (American Female)"),
            ("af_aoede", "Aoede (American Female)"),
            ("af_heart", "Heart (American Female)"),
            ("af_jessica", "Jessica (American Female)"),
            ("af_kore", "Kore (American Female)"),
            ("af_nova", "Nova (American Female)"),
            ("af_river", "River (American Female)"),
            ("af_stella", "Stella (American Female)"),
            ("am_adam", "Adam (American Male)"),
            ("am_michael", "Michael (American Male)"),
            ("am_echo", "Echo (American Male)"),
            ("am_eric", "Eric (American Male)"),
            ("am_fenrir", "Fenrir (American Male)"),
            ("am_liam", "Liam (American Male)"),
            ("am_onyx", "Onyx (American Male)"),
            ("am_puck", "Puck (American Male)"),
            ("bf_emma", "Emma (British Female)"),
            ("bf_isabella", "Isabella (British Female)"),
            ("bf_alice", "Alice (British Female)"),
            ("bf_lily", "Lily (British Female)"),
            ("bm_george", "George (British Male)"),
            ("bm_lewis", "Lewis (British Male)"),
        ];

        voices
            .iter()
            .map(|(id, name)| {
                let lang = if id.starts_with('a') {
                    "en-US"
                } else {
                    "en-GB"
                };
                VoiceInfo {
                    id: id.to_string(),
                    name: name.to_string(),
                    language: lang.to_string(),
                }
            })
            .collect()
    }
}

impl TTSBackend for KokoroBackend {
    fn synthesize(&self, request: &TTSRequest) -> Result<TTSResult, TTSError> {
        if request.text.is_empty() {
            return Err(TTSError::InvalidInput("empty text".to_string()));
        }

        // Verify the requested voice exists.
        let voices = Self::kokoro_voices();
        if !voices.iter().any(|v| v.id == request.voice_id) {
            return Err(TTSError::VoiceNotFound(request.voice_id.clone()));
        }

        // --- Step 1: Text -> phoneme IDs ---
        let phoneme_ids = Self::text_to_phoneme_ids(&request.text);

        // --- Step 2: Build ONNX input tensors ---
        // TODO: Construct the exact input tensors that the Kokoro model expects.
        // Reference: kokoroxide crate's inference pipeline.
        //
        // The Kokoro model typically expects:
        //   - "input_ids": i64 tensor of shape [1, seq_len] -- phoneme IDs
        //   - "style": f32 tensor of shape [1, 1, 256] -- voice embedding
        //   - "speed": f32 tensor of shape [1] -- speed multiplier
        //
        // For now we just log and return a stub error since we cannot run
        // inference without the correct tensor layout.
        let _phoneme_ids = phoneme_ids.clone();

        // --- Step 3: Run ONNX inference ---
        let _session = self.session.lock().map_err(|e| {
            TTSError::BackendUnavailable(format!("session mutex poisoned: {e}"))
        })?;

        // TODO: Uncomment and fill in once tensor format is known:
        //
        // let input_ids_tensor = ort::value::Tensor::from_array(
        //     ([1, phoneme_ids.len() as i64], phoneme_ids)
        // ).map_err(|e| TTSError::ModelError(format!("tensor creation failed: {e}")))?;
        //
        // let style_tensor = ort::value::Tensor::from_array(
        //     ([1_i64, 1, 256], vec![0.0f32; 256])
        // ).map_err(|e| TTSError::ModelError(format!("tensor creation failed: {e}")))?;
        //
        // let speed_tensor = ort::value::Tensor::from_array(
        //     ([1_i64], vec![request.speed])
        // ).map_err(|e| TTSError::ModelError(format!("tensor creation failed: {e}")))?;
        //
        // let outputs = session.run(ort::inputs![
        //     "input_ids" => input_ids_tensor,
        //     "style" => style_tensor,
        //     "speed" => speed_tensor,
        // ]).map_err(|e| TTSError::ModelError(format!("inference failed: {e}")))?;
        //
        // let audio_tensor = outputs[0]
        //     .try_extract_tensor::<f32>()
        //     .map_err(|e| TTSError::ModelError(format!("output extraction failed: {e}")))?;
        //
        // let samples: Vec<f32> = audio_tensor.as_slice().unwrap().to_vec();

        // TODO: Remove this stub once real inference is wired up.
        log::warn!("KokoroBackend::synthesize is a stub -- returning empty audio");
        let samples: Vec<f32> = Vec::new();

        // --- Step 4: Convert float samples to output format ---
        let sample_rate: u32 = 24000;
        let audio_data = match request.format {
            AudioFormat::RawPcm => {
                // Convert f32 [-1.0, 1.0] -> i16 PCM bytes (little-endian).
                samples
                    .iter()
                    .flat_map(|&s| {
                        let clamped = s.clamp(-1.0, 1.0);
                        let i16_val = (clamped * i16::MAX as f32) as i16;
                        i16_val.to_le_bytes()
                    })
                    .collect()
            }
            AudioFormat::Wav | AudioFormat::OggVorbis => {
                // TODO: Wrap PCM in WAV header or encode to OGG.
                // For now, return raw PCM regardless of requested format.
                log::warn!(
                    "KokoroBackend: {:?} format not yet implemented, returning RawPcm",
                    request.format
                );
                samples
                    .iter()
                    .flat_map(|&s| {
                        let clamped = s.clamp(-1.0, 1.0);
                        let i16_val = (clamped * i16::MAX as f32) as i16;
                        i16_val.to_le_bytes()
                    })
                    .collect()
            }
        };

        // --- Step 5: Generate visemes from phoneme timing ---
        let total_duration_ms = if sample_rate > 0 {
            (samples.len() as u64 * 1000 / sample_rate as u64) as u32
        } else {
            0
        };
        let visemes = Self::generate_visemes(&_phoneme_ids, total_duration_ms);

        Ok(TTSResult {
            audio_data,
            format: request.format,
            sample_rate,
            visemes: Some(visemes),
        })
    }

    fn available_voices(&self) -> Vec<VoiceInfo> {
        Self::kokoro_voices()
    }
}
