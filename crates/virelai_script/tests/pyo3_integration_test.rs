//! Integration test for PyO3 runtime. Requires Python 3.8+ installed.
#![cfg(feature = "pyo3")]

use std::fs;
use virelai_script::pyo3_runtime::PyO3Runtime;
use virelai_script::runtime::{EventData, ScriptRuntime};

#[test]
fn load_and_dispatch_script() {
    let dir = std::env::temp_dir().join("virelai_pyo3_test");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    let script = dir.join("test_handler.py");
    fs::write(&script, r#"
from virelai import ctx, on_event

@on_event("room.enter")
def on_enter(event):
    ctx.log("entered: " + str(event.get("room_id", "unknown")))
"#).unwrap();

    let mut runtime = PyO3Runtime::new().expect("Failed to init PyO3");
    runtime.load_script(&script).expect("Failed to load script");

    let handlers = runtime.registered_handlers();
    assert_eq!(handlers.len(), 1);
    assert_eq!(handlers[0].0, "room.enter");

    let data = EventData::new("room.enter").with_string("room_id", "tavern");
    let actions = runtime.dispatch_event("room.enter", &data);
    assert!(!actions.is_empty()); // Should have at least the Log action

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn evaluate_expression() {
    let mut runtime = PyO3Runtime::new().expect("Failed to init PyO3");
    let result = runtime.evaluate("2 + 3").unwrap();
    assert_eq!(result, "5");
}

#[test]
fn syntax_error_in_script_returns_err() {
    let dir = std::env::temp_dir().join("virelai_pyo3_test_err");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let script = dir.join("bad.py");
    fs::write(&script, "def broken(:\n  pass").unwrap();

    let mut runtime = PyO3Runtime::new().expect("Failed to init PyO3");
    let result = runtime.load_script(&script);
    assert!(result.is_err());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn execute_code_returns_actions() {
    let mut runtime = PyO3Runtime::new().expect("Failed to init PyO3");
    let actions = runtime.execute("from virelai import ctx; ctx.log('hello')").unwrap();
    assert_eq!(actions.len(), 1);
}

#[test]
fn dispatch_no_matching_handlers_returns_empty() {
    let mut runtime = PyO3Runtime::new().expect("Failed to init PyO3");
    let data = EventData::new("nonexistent.event");
    let actions = runtime.dispatch_event("nonexistent.event", &data);
    assert!(actions.is_empty());
}

#[test]
fn reload_script_replaces_handlers() {
    let dir = std::env::temp_dir().join("virelai_pyo3_test_reload");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    let script = dir.join("reload_test.py");
    fs::write(&script, r#"
from virelai import ctx, on_event

@on_event("room.enter")
def on_enter(event):
    ctx.log("version1")
"#).unwrap();

    let mut runtime = PyO3Runtime::new().expect("Failed to init PyO3");
    runtime.load_script(&script).unwrap();
    assert_eq!(runtime.registered_handlers().len(), 1);

    // Rewrite with a different handler
    fs::write(&script, r#"
from virelai import ctx, on_event

@on_event("room.exit")
def on_exit(event):
    ctx.log("version2")
"#).unwrap();

    runtime.reload_script(&script).unwrap();
    let handlers = runtime.registered_handlers();
    assert_eq!(handlers.len(), 1);
    assert_eq!(handlers[0].0, "room.exit");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn handler_exception_discards_actions_and_continues() {
    let dir = std::env::temp_dir().join("virelai_pyo3_test_exc");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    let script = dir.join("exc_test.py");
    fs::write(&script, r#"
from virelai import ctx, on_event

@on_event("room.enter")
def bad_handler(event):
    ctx.log("before error")
    raise ValueError("intentional error")

@on_event("room.enter")
def good_handler(event):
    ctx.log("after error handler")
"#).unwrap();

    let mut runtime = PyO3Runtime::new().expect("Failed to init PyO3");
    runtime.load_script(&script).unwrap();

    let data = EventData::new("room.enter").with_string("room_id", "tavern");
    let actions = runtime.dispatch_event("room.enter", &data);

    // bad_handler's actions are discarded; good_handler's Log action remains
    assert_eq!(actions.len(), 1);

    let _ = fs::remove_dir_all(&dir);
}
