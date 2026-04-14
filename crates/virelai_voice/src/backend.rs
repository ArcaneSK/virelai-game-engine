use crate::voice_profile::{TTSError, TTSRequest, TTSResult, VoiceInfo};

/// Trait for TTS synthesis backends.
///
/// Implementations must be `Send` so they can be used from async contexts
/// or moved between threads.
pub trait TTSBackend: Send {
    /// Synthesize speech from a text request.
    /// Returns audio data and optional viseme timing on success.
    fn synthesize(&self, request: &TTSRequest) -> Result<TTSResult, TTSError>;

    /// List voices available from this backend.
    fn available_voices(&self) -> Vec<VoiceInfo>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::voice_profile::AudioFormat;

    /// A minimal mock backend to verify the trait compiles and is object-safe.
    struct MockBackend;

    impl TTSBackend for MockBackend {
        fn synthesize(&self, request: &TTSRequest) -> Result<TTSResult, TTSError> {
            if request.text.is_empty() {
                return Err(TTSError::InvalidInput("empty text".to_string()));
            }
            Ok(TTSResult {
                audio_data: vec![0u8; 16],
                format: request.format,
                sample_rate: 24000,
                visemes: None,
            })
        }

        fn available_voices(&self) -> Vec<VoiceInfo> {
            vec![VoiceInfo {
                id: "mock".to_string(),
                name: "Mock Voice".to_string(),
                language: "en-US".to_string(),
            }]
        }
    }

    #[test]
    fn mock_backend_synthesize() {
        let backend = MockBackend;
        let req = TTSRequest {
            text: "Hello".to_string(),
            voice_id: "mock".to_string(),
            speed: 1.0,
            pitch: 0.0,
            format: AudioFormat::Wav,
        };
        let result = backend.synthesize(&req).unwrap();
        assert_eq!(result.audio_data.len(), 16);
        assert_eq!(result.format, AudioFormat::Wav);
    }

    #[test]
    fn mock_backend_available_voices() {
        let backend = MockBackend;
        let voices = backend.available_voices();
        assert_eq!(voices.len(), 1);
        assert_eq!(voices[0].id, "mock");
    }

    #[test]
    fn trait_is_object_safe_and_send() {
        let backend = MockBackend;
        // Verify Send bound
        fn assert_send<T: Send>(_: &T) {}
        assert_send(&backend);
        // Verify object safety (can be used as trait object)
        let _boxed: Box<dyn TTSBackend> = Box::new(backend);
    }
}
