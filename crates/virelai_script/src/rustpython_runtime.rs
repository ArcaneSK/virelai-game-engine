//! Stub RustPython runtime for future WASM targets.
//!
//! Not yet fully implemented -- all methods return Ok/empty and log warnings.
//! The `rustpython-vm` dependency is not yet added to Cargo.toml because a
//! compatible version (0.4+) may not be published. This module compiles as
//! a pure-Rust stub without the actual RustPython crate. Once a compatible
//! version is available, add `rustpython-vm = "0.4"` as an optional dep
//! gated behind the `rustpython` feature and replace these stubs with real
//! RustPython VM calls.

use std::path::Path;

use crate::actions::ScriptAction;
use crate::runtime::{EventData, ScriptRuntime};

/// Stub RustPython-backed ScriptRuntime.
/// All operations log warnings and return empty/default values.
pub struct RustPythonRuntime;

impl RustPythonRuntime {
    pub fn new() -> Result<Self, String> {
        log::warn!("RustPython runtime is not yet fully implemented");
        Ok(Self)
    }
}

impl ScriptRuntime for RustPythonRuntime {
    fn load_script(&mut self, path: &Path) -> Result<(), String> {
        log::warn!("RustPython load_script not implemented: {}", path.display());
        Ok(())
    }

    fn reload_script(&mut self, path: &Path) -> Result<(), String> {
        log::warn!(
            "RustPython reload_script not implemented: {}",
            path.display()
        );
        Ok(())
    }

    fn dispatch_event(&mut self, event_name: &str, _event_data: &EventData) -> Vec<ScriptAction> {
        log::warn!(
            "RustPython dispatch_event not implemented: {}",
            event_name
        );
        Vec::new()
    }

    fn evaluate(&mut self, _code: &str) -> Result<String, String> {
        log::warn!("RustPython evaluate not implemented");
        Err("RustPython runtime not yet implemented".to_string())
    }

    fn execute(&mut self, _code: &str) -> Result<Vec<ScriptAction>, String> {
        log::warn!("RustPython execute not implemented");
        Err("RustPython runtime not yet implemented".to_string())
    }

    fn registered_handlers(&self) -> Vec<(String, String)> {
        Vec::new()
    }
}
