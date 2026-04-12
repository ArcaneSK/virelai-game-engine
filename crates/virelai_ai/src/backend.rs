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
