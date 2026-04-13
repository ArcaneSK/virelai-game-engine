use virelai_debug::console::DebugConsole;

#[test]
fn new_console_is_closed_and_empty() {
    let console = DebugConsole::new();
    assert!(!console.is_open());
    assert!(console.input_buffer().is_empty());
}

#[test]
fn push_char_appends_to_input_buffer() {
    let mut console = DebugConsole::new();
    console.push_char('h');
    console.push_char('i');
    assert_eq!(console.input_buffer(), "hi");
}

#[test]
fn backspace_removes_last_character() {
    let mut console = DebugConsole::new();
    console.push_char('a');
    console.push_char('b');
    console.backspace();
    assert_eq!(console.input_buffer(), "a");
}

#[test]
fn backspace_on_empty_does_nothing() {
    let mut console = DebugConsole::new();
    console.backspace(); // should not panic
    assert!(console.input_buffer().is_empty());
}

#[test]
fn execute_clears_input_and_adds_to_history() {
    let mut console = DebugConsole::new();
    console.push_char('h');
    console.push_char('i');
    let input = console.take_input();
    assert_eq!(input, "hi");
    assert!(console.input_buffer().is_empty());
    assert_eq!(console.history_len(), 1);
}

#[test]
fn history_up_navigates_to_previous_entry() {
    let mut console = DebugConsole::new();
    // Add two commands to history
    console.push_char('a');
    let _ = console.take_input();
    console.push_char('b');
    let _ = console.take_input();

    console.history_up();
    assert_eq!(console.input_buffer(), "b");
    console.history_up();
    assert_eq!(console.input_buffer(), "a");
}

#[test]
fn history_down_navigates_forward() {
    let mut console = DebugConsole::new();
    console.push_char('a');
    let _ = console.take_input();
    console.push_char('b');
    let _ = console.take_input();

    console.history_up();
    console.history_up();
    assert_eq!(console.input_buffer(), "a");
    console.history_down();
    assert_eq!(console.input_buffer(), "b");
    console.history_down();
    assert!(console.input_buffer().is_empty());
}

#[test]
fn history_up_at_start_stays_at_oldest() {
    let mut console = DebugConsole::new();
    console.push_char('x');
    let _ = console.take_input();

    console.history_up();
    console.history_up();
    console.history_up(); // should not go past oldest
    assert_eq!(console.input_buffer(), "x");
}

#[test]
fn tab_complete_matches_prefix() {
    let mut console = DebugConsole::new();
    console.push_char('h');
    let candidates = vec![
        "help".to_string(),
        "hotspots".to_string(),
        "flags".to_string(),
    ];
    console.tab_complete(&candidates);
    let buf = console.input_buffer().to_string();
    assert!(buf == "help" || buf == "hotspots");
}

#[test]
fn tab_complete_cycles_through_matches() {
    let mut console = DebugConsole::new();
    console.push_char('h');
    let candidates = vec!["help".to_string(), "hotspots".to_string()];
    console.tab_complete(&candidates);
    let first = console.input_buffer().to_string();
    console.tab_complete(&candidates);
    let second = console.input_buffer().to_string();
    assert_ne!(first, second);
}

#[test]
fn output_lines_capped_at_100() {
    let mut console = DebugConsole::new();
    for i in 0..120 {
        console.push_output(&format!("line {}", i));
    }
    assert_eq!(console.output_lines().len(), 100);
    // Should have kept the most recent lines
    assert!(console.output_lines().last().unwrap().contains("119"));
}

#[test]
fn push_output_lines_adds_multiple() {
    let mut console = DebugConsole::new();
    console.push_output_lines(&["one".to_string(), "two".to_string()]);
    assert_eq!(console.output_lines().len(), 2);
}

#[test]
fn clear_output_empties_log() {
    let mut console = DebugConsole::new();
    console.push_output("hello");
    console.clear_output();
    assert!(console.output_lines().is_empty());
}
