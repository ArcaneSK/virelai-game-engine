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
