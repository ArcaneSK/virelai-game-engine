use crate::backend::TTSBackend;
use crate::voice_profile::{AudioFormat, TTSError, TTSRequest, TTSResult, VoiceInfo};

/// Which cloud TTS provider to target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TTSProvider {
    /// OpenAI TTS API (`/v1/audio/speech`).
    OpenAI,
    /// ElevenLabs TTS API (`/v1/text-to-speech/{voice_id}`).
    ElevenLabs,
}

/// HTTP-based TTS backend for cloud API providers (OpenAI, ElevenLabs).
///
/// Uses `reqwest::blocking::Client` -- same pattern as `virelai_ai::HttpBackend`.
/// No streaming; the full audio buffer is returned in one shot.
pub struct HttpTTSBackend {
    provider: TTSProvider,
    base_url: String,
    api_key: Option<String>,
    model: String,
    client: reqwest::blocking::Client,
}

impl HttpTTSBackend {
    /// Create a new HTTP TTS backend.
    ///
    /// * `provider` -- which cloud API to target.
    /// * `base_url` -- root URL without trailing slash (e.g. `"https://api.openai.com/v1"`).
    /// * `api_key` -- bearer token; `None` for unauthenticated / local proxy.
    /// * `model` -- model name (e.g. `"tts-1"`, `"eleven_multilingual_v2"`).
    /// * `timeout_secs` -- HTTP request timeout.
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
        Self {
            provider,
            base_url,
            api_key,
            model,
            client,
        }
    }

    /// Build JSON request body for the OpenAI `/v1/audio/speech` endpoint.
    ///
    /// See <https://platform.openai.com/docs/api-reference/audio/createSpeech>.
    pub fn build_openai_request(&self, text: &str, voice_id: &str, speed: f32) -> String {
        let body = serde_json::json!({
            "model": self.model,
            "input": text,
            "voice": voice_id,
            "speed": speed,
            "response_format": "pcm",
        });
        body.to_string()
    }

    /// Build JSON request body for the ElevenLabs `/v1/text-to-speech/{voice_id}` endpoint.
    ///
    /// See <https://docs.elevenlabs.io/api-reference/text-to-speech>.
    pub fn build_elevenlabs_request(&self, text: &str) -> String {
        let body = serde_json::json!({
            "text": text,
            "model_id": self.model,
            "voice_settings": {
                "stability": 0.5,
                "similarity_boost": 0.75,
            },
        });
        body.to_string()
    }

    /// Hardcoded voice list for OpenAI TTS.
    fn openai_voices() -> Vec<VoiceInfo> {
        ["alloy", "ash", "ballad", "coral", "echo", "fable", "onyx", "nova", "sage", "shimmer"]
            .iter()
            .map(|id| VoiceInfo {
                id: id.to_string(),
                name: capitalize(id),
                language: "en-US".to_string(),
            })
            .collect()
    }

    /// Hardcoded voice list for ElevenLabs.
    fn elevenlabs_voices() -> Vec<VoiceInfo> {
        [
            ("rachel", "Rachel"),
            ("domi", "Domi"),
            ("bella", "Bella"),
            ("antoni", "Antoni"),
            ("elli", "Elli"),
            ("josh", "Josh"),
            ("arnold", "Arnold"),
            ("adam", "Adam"),
            ("sam", "Sam"),
        ]
        .iter()
        .map(|(id, name)| VoiceInfo {
            id: id.to_string(),
            name: name.to_string(),
            language: "en-US".to_string(),
        })
        .collect()
    }
}

impl TTSBackend for HttpTTSBackend {
    fn synthesize(&self, request: &TTSRequest) -> Result<TTSResult, TTSError> {
        if request.text.is_empty() {
            return Err(TTSError::InvalidInput("empty text".to_string()));
        }

        let (url, body) = match self.provider {
            TTSProvider::OpenAI => {
                let url = format!("{}/audio/speech", self.base_url);
                let body = self.build_openai_request(&request.text, &request.voice_id, request.speed);
                (url, body)
            }
            TTSProvider::ElevenLabs => {
                let url = format!(
                    "{}/text-to-speech/{}",
                    self.base_url, request.voice_id
                );
                let body = self.build_elevenlabs_request(&request.text);
                (url, body)
            }
        };

        let mut http_request = self
            .client
            .post(&url)
            .header("Content-Type", "application/json")
            .body(body);

        if let Some(ref key) = self.api_key {
            http_request = http_request.header("Authorization", format!("Bearer {}", key));
        }

        let response = http_request.send().map_err(|e| {
            if e.is_timeout() {
                TTSError::NetworkError("request timed out".to_string())
            } else {
                TTSError::NetworkError(e.to_string())
            }
        })?;

        let status = response.status();
        if !status.is_success() {
            let error_body = response
                .text()
                .unwrap_or_else(|_| "unknown error".to_string());
            return Err(TTSError::NetworkError(format!(
                "HTTP {}: {}",
                status, error_body
            )));
        }

        let audio_data = response
            .bytes()
            .map_err(|e| TTSError::NetworkError(format!("failed to read response: {}", e)))?
            .to_vec();

        Ok(TTSResult {
            audio_data,
            format: AudioFormat::RawPcm,
            sample_rate: 24000,
            visemes: None,
        })
    }

    fn available_voices(&self) -> Vec<VoiceInfo> {
        match self.provider {
            TTSProvider::OpenAI => Self::openai_voices(),
            TTSProvider::ElevenLabs => Self::elevenlabs_voices(),
        }
    }
}

/// Capitalize the first character of a string.
fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(c) => c.to_uppercase().to_string() + chars.as_str(),
    }
}
