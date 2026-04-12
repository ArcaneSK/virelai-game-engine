use crate::backend::{AIBackend, AIError};
use crate::context::AIContext;
use crate::validation::validate_response;

/// Top-level AI generation: assembles context into a prompt, calls the backend,
/// validates the response, and returns the generated text.
pub fn generate_response(
    context: &AIContext,
    backend: &dyn AIBackend,
    max_tokens: u32,
) -> Result<String, AIError> {
    let request = context.build_request(max_tokens);
    let response_text = backend.generate(request)?;

    // Validate against secrets
    validate_response(&response_text, &context.secrets)
        .map_err(AIError::ConstraintViolation)?;

    Ok(response_text)
}
