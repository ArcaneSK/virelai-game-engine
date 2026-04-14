use virelai_voice::http_tts::{HttpTTSBackend, TTSProvider};
use virelai_voice::backend::TTSBackend;

/// Verify the OpenAI JSON body has the expected fields.
#[test]
fn build_openai_request_body() {
    let backend = HttpTTSBackend::new(
        TTSProvider::OpenAI,
        "https://api.openai.com/v1".to_string(),
        Some("sk-test".to_string()),
        "tts-1".to_string(),
        30,
    );

    let json_str = backend.build_openai_request("Hello world", "alloy", 1.2);
    let json: serde_json::Value = serde_json::from_str(&json_str).expect("valid JSON");

    assert_eq!(json["model"], "tts-1");
    assert_eq!(json["input"], "Hello world");
    assert_eq!(json["voice"], "alloy");
    let speed = json["speed"].as_f64().expect("speed is a number");
    assert!((speed - 1.2).abs() < 0.01, "speed should be ~1.2, got {speed}");
    assert_eq!(json["response_format"], "pcm");
}

/// Verify the ElevenLabs JSON body has the expected fields.
#[test]
fn build_elevenlabs_request_body() {
    let backend = HttpTTSBackend::new(
        TTSProvider::ElevenLabs,
        "https://api.elevenlabs.io/v1".to_string(),
        Some("el-test".to_string()),
        "eleven_multilingual_v2".to_string(),
        30,
    );

    let json_str = backend.build_elevenlabs_request("Hello world");
    let json: serde_json::Value = serde_json::from_str(&json_str).expect("valid JSON");

    assert_eq!(json["text"], "Hello world");
    assert_eq!(json["model_id"], "eleven_multilingual_v2");
    assert!(json["voice_settings"]["stability"].is_number());
    assert!(json["voice_settings"]["similarity_boost"].is_number());
}

/// OpenAI should list known voices (alloy, echo, nova, etc.).
#[test]
fn available_voices_openai() {
    let backend = HttpTTSBackend::new(
        TTSProvider::OpenAI,
        "https://api.openai.com/v1".to_string(),
        None,
        "tts-1".to_string(),
        30,
    );

    let voices = backend.available_voices();
    assert!(!voices.is_empty());

    let ids: Vec<&str> = voices.iter().map(|v| v.id.as_str()).collect();
    assert!(ids.contains(&"alloy"));
    assert!(ids.contains(&"echo"));
    assert!(ids.contains(&"nova"));
    assert!(ids.contains(&"shimmer"));

    // Every voice should have a non-empty name and language
    for v in &voices {
        assert!(!v.name.is_empty());
        assert_eq!(v.language, "en-US");
    }
}

/// ElevenLabs should list known voices (rachel, bella, josh, etc.).
#[test]
fn available_voices_elevenlabs() {
    let backend = HttpTTSBackend::new(
        TTSProvider::ElevenLabs,
        "https://api.elevenlabs.io/v1".to_string(),
        None,
        "eleven_multilingual_v2".to_string(),
        30,
    );

    let voices = backend.available_voices();
    assert!(!voices.is_empty());

    let ids: Vec<&str> = voices.iter().map(|v| v.id.as_str()).collect();
    assert!(ids.contains(&"rachel"));
    assert!(ids.contains(&"bella"));
    assert!(ids.contains(&"josh"));
    assert!(ids.contains(&"adam"));

    for v in &voices {
        assert!(!v.name.is_empty());
        assert_eq!(v.language, "en-US");
    }
}
