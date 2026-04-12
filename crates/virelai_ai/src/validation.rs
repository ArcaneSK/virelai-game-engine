/// Validate an AI-generated response against constraints.
///
/// Returns `Ok(())` if the response is valid, or `Err(reason)` if it fails.
///
/// Checks:
/// 1. Response is not empty/whitespace-only.
/// 2. Response does not contain any secret substrings (case-insensitive).
pub fn validate_response(response: &str, secrets: &[String]) -> Result<(), String> {
    // Empty/whitespace check
    if response.trim().is_empty() {
        return Err("empty response".to_string());
    }

    // Secrets filter (case-insensitive substring)
    let response_lower = response.to_lowercase();
    for secret in secrets {
        if response_lower.contains(&secret.to_lowercase()) {
            return Err(format!("secret leaked: response contains '{}'", secret));
        }
    }

    Ok(())
}
