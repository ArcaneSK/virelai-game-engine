use crate::viseme::VisemeData;

/// Audio format for TTS output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioFormat {
    /// 16-bit PCM WAV.
    Wav,
    /// Ogg Vorbis.
    OggVorbis,
    /// Raw PCM samples (signed 16-bit, mono).
    RawPcm,
}

/// A request to synthesize speech.
#[derive(Debug, Clone)]
pub struct TTSRequest {
    /// The text to synthesize.
    pub text: String,
    /// Voice identifier (backend-specific, e.g. "alloy", "echo").
    pub voice_id: String,
    /// Speed multiplier. 1.0 = normal.
    pub speed: f32,
    /// Pitch adjustment in semitones. 0.0 = no change.
    pub pitch: f32,
    /// Desired output format.
    pub format: AudioFormat,
}

/// The result of a successful TTS synthesis.
#[derive(Debug, Clone)]
pub struct TTSResult {
    /// Raw audio bytes in the requested format.
    pub audio_data: Vec<u8>,
    /// The audio format of the returned data.
    pub format: AudioFormat,
    /// Sample rate in Hz (e.g. 24000, 44100).
    pub sample_rate: u32,
    /// Optional viseme timing data for lip-sync.
    pub visemes: Option<VisemeData>,
}

/// Errors that can occur during TTS synthesis.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TTSError {
    /// The requested voice was not found.
    VoiceNotFound(String),
    /// Network or API error.
    NetworkError(String),
    /// The TTS backend is not available or not initialized.
    BackendUnavailable(String),
    /// The input text was empty or invalid.
    InvalidInput(String),
    /// Model loading or inference error (for local backends).
    ModelError(String),
}

impl std::fmt::Display for TTSError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::VoiceNotFound(v) => write!(f, "voice not found: {v}"),
            Self::NetworkError(e) => write!(f, "network error: {e}"),
            Self::BackendUnavailable(e) => write!(f, "backend unavailable: {e}"),
            Self::InvalidInput(e) => write!(f, "invalid input: {e}"),
            Self::ModelError(e) => write!(f, "model error: {e}"),
        }
    }
}

impl std::error::Error for TTSError {}

/// Information about an available voice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoiceInfo {
    /// Unique voice identifier.
    pub id: String,
    /// Human-readable display name.
    pub name: String,
    /// Language code (e.g. "en-US").
    pub language: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn construct_tts_request() {
        let req = TTSRequest {
            text: "Hello world".to_string(),
            voice_id: "alloy".to_string(),
            speed: 1.0,
            pitch: 0.0,
            format: AudioFormat::Wav,
        };
        assert_eq!(req.text, "Hello world");
        assert_eq!(req.voice_id, "alloy");
        assert_eq!(req.speed, 1.0);
        assert_eq!(req.pitch, 0.0);
        assert_eq!(req.format, AudioFormat::Wav);
    }

    #[test]
    fn audio_format_variants() {
        assert_ne!(AudioFormat::Wav, AudioFormat::OggVorbis);
        assert_ne!(AudioFormat::OggVorbis, AudioFormat::RawPcm);
        assert_ne!(AudioFormat::RawPcm, AudioFormat::Wav);

        // Copy semantics
        let fmt = AudioFormat::Wav;
        let fmt2 = fmt;
        assert_eq!(fmt, fmt2);
    }

    #[test]
    fn tts_error_display() {
        let err = TTSError::VoiceNotFound("unknown_voice".to_string());
        assert_eq!(format!("{err}"), "voice not found: unknown_voice");

        let err = TTSError::NetworkError("timeout".to_string());
        assert_eq!(format!("{err}"), "network error: timeout");

        let err = TTSError::BackendUnavailable("not initialized".to_string());
        assert_eq!(format!("{err}"), "backend unavailable: not initialized");

        let err = TTSError::InvalidInput("empty text".to_string());
        assert_eq!(format!("{err}"), "invalid input: empty text");

        let err = TTSError::ModelError("load failed".to_string());
        assert_eq!(format!("{err}"), "model error: load failed");
    }

    #[test]
    fn tts_result_with_visemes() {
        let result = TTSResult {
            audio_data: vec![0u8; 100],
            format: AudioFormat::RawPcm,
            sample_rate: 24000,
            visemes: None,
        };
        assert_eq!(result.audio_data.len(), 100);
        assert_eq!(result.format, AudioFormat::RawPcm);
        assert_eq!(result.sample_rate, 24000);
        assert!(result.visemes.is_none());
    }

    #[test]
    fn voice_info_construction() {
        let info = VoiceInfo {
            id: "alloy".to_string(),
            name: "Alloy".to_string(),
            language: "en-US".to_string(),
        };
        assert_eq!(info.id, "alloy");
        assert_eq!(info.name, "Alloy");
        assert_eq!(info.language, "en-US");
    }
}
