use virelai_ai::validation::validate_response;

#[test]
fn clean_response_passes() {
    let secrets = vec!["treasure location".to_string()];
    let result = validate_response("The seas are rough these days.", &secrets);
    assert!(result.is_ok());
}

#[test]
fn empty_response_fails() {
    let secrets = vec![];
    let result = validate_response("", &secrets);
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("empty"));
}

#[test]
fn whitespace_only_response_fails() {
    let secrets = vec![];
    let result = validate_response("   \n\t  ", &secrets);
    assert!(result.is_err());
}

#[test]
fn secret_detected_fails() {
    let secrets = vec!["treasure location".to_string()];
    let result = validate_response("I know about the treasure location in the cave.", &secrets);
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("secret"));
}

#[test]
fn secret_detected_case_insensitive() {
    let secrets = vec!["Treasure Location".to_string()];
    let result = validate_response("the treasure location is hidden", &secrets);
    assert!(result.is_err());
}

#[test]
fn no_secrets_always_passes_content_check() {
    let secrets: Vec<String> = vec![];
    let result = validate_response("Any text here is fine.", &secrets);
    assert!(result.is_ok());
}
