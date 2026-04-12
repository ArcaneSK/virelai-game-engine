use virelai_ai::context::{AIContext, DialogTurn};

#[test]
fn system_prompt_includes_personality() {
    let ctx = AIContext {
        character_id: "innkeeper".to_string(),
        personality: "Grizzled innkeeper".to_string(),
        speech_style: "Direct and plain".to_string(),
        knowledge: vec!["local legends".to_string()],
        secrets: vec!["treasure location".to_string()],
        conversation_history: vec![],
        game_flags: std::collections::HashMap::new(),
        player_inventory: vec![],
        node_constraints: None,
    };
    let request = ctx.build_request(200);
    assert!(request.system_prompt.contains("innkeeper"));
    assert!(request.system_prompt.contains("Grizzled innkeeper"));
    assert!(request.system_prompt.contains("Direct and plain"));
}

#[test]
fn system_prompt_includes_knowledge() {
    let ctx = AIContext {
        character_id: "innkeeper".to_string(),
        personality: "Grizzled".to_string(),
        speech_style: "Plain".to_string(),
        knowledge: vec!["local legends".to_string(), "ship routes".to_string()],
        secrets: vec![],
        conversation_history: vec![],
        game_flags: std::collections::HashMap::new(),
        player_inventory: vec![],
        node_constraints: None,
    };
    let request = ctx.build_request(200);
    assert!(request.system_prompt.contains("local legends"));
    assert!(request.system_prompt.contains("ship routes"));
}

#[test]
fn system_prompt_includes_secrets_warning() {
    let ctx = AIContext {
        character_id: "innkeeper".to_string(),
        personality: "Grizzled".to_string(),
        speech_style: "Plain".to_string(),
        knowledge: vec![],
        secrets: vec!["treasure location".to_string()],
        conversation_history: vec![],
        game_flags: std::collections::HashMap::new(),
        player_inventory: vec![],
        node_constraints: None,
    };
    let request = ctx.build_request(200);
    assert!(request.system_prompt.contains("NEVER reveal"));
    assert!(request.system_prompt.contains("treasure location"));
}

#[test]
fn system_prompt_includes_constraints() {
    let ctx = AIContext {
        character_id: "innkeeper".to_string(),
        personality: "Grizzled".to_string(),
        speech_style: "Plain".to_string(),
        knowledge: vec![],
        secrets: vec![],
        conversation_history: vec![],
        game_flags: std::collections::HashMap::new(),
        player_inventory: vec![],
        node_constraints: Some("Keep under 100 words.".to_string()),
    };
    let request = ctx.build_request(200);
    assert!(request.system_prompt.contains("Keep under 100 words."));
}

#[test]
fn user_prompt_includes_conversation_history() {
    let ctx = AIContext {
        character_id: "innkeeper".to_string(),
        personality: "Grizzled".to_string(),
        speech_style: "Plain".to_string(),
        knowledge: vec![],
        secrets: vec![],
        conversation_history: vec![
            DialogTurn { speaker: "innkeeper".to_string(), text: "Welcome!".to_string() },
            DialogTurn { speaker: "player".to_string(), text: "Tell me about ships.".to_string() },
        ],
        game_flags: std::collections::HashMap::new(),
        player_inventory: vec![],
        node_constraints: None,
    };
    let request = ctx.build_request(200);
    assert!(request.user_prompt.contains("innkeeper: Welcome!"));
    assert!(request.user_prompt.contains("player: Tell me about ships."));
}

#[test]
fn user_prompt_includes_inventory_and_flags() {
    let mut flags = std::collections::HashMap::new();
    flags.insert("talked_about_ship".to_string(), true);
    flags.insert("has_coin".to_string(), true);
    flags.insert("unused_flag".to_string(), false);
    let ctx = AIContext {
        character_id: "innkeeper".to_string(),
        personality: "Grizzled".to_string(),
        speech_style: "Plain".to_string(),
        knowledge: vec![],
        secrets: vec![],
        conversation_history: vec![],
        game_flags: flags,
        player_inventory: vec!["rusty_key".to_string(), "oil_can".to_string()],
        node_constraints: None,
    };
    let request = ctx.build_request(200);
    assert!(request.user_prompt.contains("rusty_key"));
    assert!(request.user_prompt.contains("oil_can"));
    // Only true flags are included
    assert!(request.user_prompt.contains("talked_about_ship"));
    assert!(request.user_prompt.contains("has_coin"));
    assert!(!request.user_prompt.contains("unused_flag"));
}

#[test]
fn conversation_history_capped_at_20_turns() {
    let mut history = Vec::new();
    for i in 0..30 {
        history.push(DialogTurn {
            speaker: "npc".to_string(),
            text: format!("Line {}", i),
        });
    }
    let ctx = AIContext {
        character_id: "npc".to_string(),
        personality: "Test".to_string(),
        speech_style: "Test".to_string(),
        knowledge: vec![],
        secrets: vec![],
        conversation_history: history,
        game_flags: std::collections::HashMap::new(),
        player_inventory: vec![],
        node_constraints: None,
    };
    let request = ctx.build_request(200);
    // Should contain turns 10-29 (last 20), not turn 0-9
    assert!(!request.user_prompt.contains("Line 0"));
    assert!(!request.user_prompt.contains("Line 9"));
    assert!(request.user_prompt.contains("Line 10"));
    assert!(request.user_prompt.contains("Line 29"));
}

#[test]
fn build_request_sets_max_tokens() {
    let ctx = AIContext {
        character_id: "npc".to_string(),
        personality: "Test".to_string(),
        speech_style: "Test".to_string(),
        knowledge: vec![],
        secrets: vec![],
        conversation_history: vec![],
        game_flags: std::collections::HashMap::new(),
        player_inventory: vec![],
        node_constraints: None,
    };
    let request = ctx.build_request(150);
    assert_eq!(request.max_tokens, 150);
}
