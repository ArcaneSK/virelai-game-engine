//! PyO3-backed ScriptRuntime using CPython.
//!
//! All Python execution happens on the main thread. Thread-local storage
//! provides the bridge between PyO3 `#[pymethods]` API structs and the
//! Rust action buffer / engine snapshot.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::CString;
use std::path::Path;

use pyo3::prelude::*;
use pyo3::types::{PyCFunction, PyDict};

use crate::actions::ScriptAction;
use crate::api::EngineContextSnapshot;
use crate::decorators::HandlerRegistry;
use crate::runtime::{EventData, EventValue, ScriptRuntime};

// ---------------------------------------------------------------------------
// Thread-local state shared between Rust and the PyO3 API classes
// ---------------------------------------------------------------------------

thread_local! {
    /// Collects write actions pushed by Python API calls.
    pub(crate) static ACTION_BUFFER: RefCell<Vec<ScriptAction>> = const { RefCell::new(Vec::new()) };
    /// Read-only engine state snapshot available to Python API calls.
    pub(crate) static SNAPSHOT: RefCell<Option<EngineContextSnapshot>> = const { RefCell::new(None) };
    /// Temporary storage for handlers registered during script loading via @on_event.
    static PENDING_HANDLERS: RefCell<Vec<(String, PyObject)>> = const { RefCell::new(Vec::new()) };
}

// ---------------------------------------------------------------------------
// Python API classes — reads from SNAPSHOT, writes to ACTION_BUFFER
// ---------------------------------------------------------------------------

#[pyclass]
struct FlagsAPI;

#[pymethods]
impl FlagsAPI {
    fn get(&self, name: &str) -> bool {
        SNAPSHOT.with(|s| {
            s.borrow()
                .as_ref()
                .and_then(|snap| snap.get_flag(name))
                .unwrap_or(false)
        })
    }

    fn set(&self, name: &str, value: bool) {
        ACTION_BUFFER.with(|buf| {
            buf.borrow_mut().push(ScriptAction::SetFlag {
                key: name.to_string(),
                value,
            });
        });
    }

    fn all(&self) -> HashMap<String, bool> {
        SNAPSHOT.with(|s| {
            s.borrow()
                .as_ref()
                .map(|snap| snap.flags_map())
                .unwrap_or_default()
        })
    }
}

#[pyclass]
struct InventoryAPI;

#[pymethods]
impl InventoryAPI {
    fn has(&self, item_id: &str) -> bool {
        SNAPSHOT.with(|s| {
            s.borrow()
                .as_ref()
                .map(|snap| snap.has_item(item_id))
                .unwrap_or(false)
        })
    }

    fn items(&self) -> Vec<String> {
        SNAPSHOT.with(|s| {
            s.borrow()
                .as_ref()
                .map(|snap| snap.inventory.clone())
                .unwrap_or_default()
        })
    }

    fn add(&self, item_id: &str) {
        ACTION_BUFFER.with(|buf| {
            buf.borrow_mut()
                .push(ScriptAction::AddItem { item_id: item_id.to_string() });
        });
    }

    fn remove(&self, item_id: &str) {
        ACTION_BUFFER.with(|buf| {
            buf.borrow_mut()
                .push(ScriptAction::RemoveItem { item_id: item_id.to_string() });
        });
    }
}

#[pyclass]
struct DialogAPI;

#[pymethods]
impl DialogAPI {
    fn active(&self) -> bool {
        SNAPSHOT.with(|s| {
            s.borrow()
                .as_ref()
                .map(|snap| snap.dialog_active)
                .unwrap_or(false)
        })
    }

    fn node_id(&self) -> Option<String> {
        SNAPSHOT.with(|s| {
            s.borrow()
                .as_ref()
                .and_then(|snap| snap.dialog_node.as_ref().map(|n| n.node_id.clone()))
        })
    }

    fn node_text(&self) -> Option<String> {
        SNAPSHOT.with(|s| {
            s.borrow()
                .as_ref()
                .and_then(|snap| snap.dialog_node.as_ref().map(|n| n.text.clone()))
        })
    }

    fn start(&self, character_id: &str, start_node: &str) {
        ACTION_BUFFER.with(|buf| {
            buf.borrow_mut().push(ScriptAction::StartDialog {
                character_id: character_id.to_string(),
                start_node: start_node.to_string(),
            });
        });
    }
}

#[pyclass]
struct SceneAPI;

#[pymethods]
impl SceneAPI {
    fn current_room(&self) -> String {
        SNAPSHOT.with(|s| {
            s.borrow()
                .as_ref()
                .map(|snap| snap.current_room.clone())
                .unwrap_or_default()
        })
    }

    fn hotspots(&self) -> Vec<String> {
        SNAPSHOT.with(|s| {
            s.borrow()
                .as_ref()
                .map(|snap| snap.hotspot_names())
                .unwrap_or_default()
        })
    }

    fn hotspot_name(&self, hotspot_id: &str) -> Option<String> {
        SNAPSHOT.with(|s| {
            s.borrow()
                .as_ref()
                .and_then(|snap| snap.get_hotspot(hotspot_id).map(|n| n.to_string()))
        })
    }

    fn go_to_room(&self, room_id: &str) {
        ACTION_BUFFER.with(|buf| {
            buf.borrow_mut()
                .push(ScriptAction::GoToRoom { room_id: room_id.to_string() });
        });
    }
}

#[pyclass]
struct CameraAPI;

#[pymethods]
impl CameraAPI {
    fn position(&self) -> (f32, f32) {
        SNAPSHOT.with(|s| {
            s.borrow()
                .as_ref()
                .map(|snap| snap.camera_position)
                .unwrap_or((0.0, 0.0))
        })
    }

    fn set_position(&self, x: f32, y: f32) {
        ACTION_BUFFER.with(|buf| {
            buf.borrow_mut()
                .push(ScriptAction::SetCameraPosition { x, y });
        });
    }

    fn set_follow_speed(&self, speed: f32) {
        ACTION_BUFFER.with(|buf| {
            buf.borrow_mut()
                .push(ScriptAction::SetCameraFollowSpeed { speed });
        });
    }
}

#[pyclass]
struct AudioAPI;

#[pymethods]
impl AudioAPI {
    fn play_music(&self, path: &str) {
        ACTION_BUFFER.with(|buf| {
            buf.borrow_mut()
                .push(ScriptAction::PlayMusic { path: path.to_string() });
        });
    }

    fn stop_music(&self) {
        ACTION_BUFFER.with(|buf| {
            buf.borrow_mut().push(ScriptAction::StopMusic);
        });
    }
}

#[pyclass]
struct AnimationAPI;

#[pymethods]
impl AnimationAPI {
    fn state(&self) -> String {
        SNAPSHOT.with(|s| {
            s.borrow()
                .as_ref()
                .map(|snap| snap.animation_state.clone())
                .unwrap_or_default()
        })
    }

    fn set_state(&self, state_name: &str) {
        ACTION_BUFFER.with(|buf| {
            buf.borrow_mut().push(ScriptAction::SetAnimationState {
                state_name: state_name.to_string(),
            });
        });
    }
}

#[pyclass]
struct PlayerAPI;

#[pymethods]
impl PlayerAPI {
    fn position(&self) -> (f32, f32) {
        SNAPSHOT.with(|s| {
            s.borrow()
                .as_ref()
                .map(|snap| snap.player_position)
                .unwrap_or((0.0, 0.0))
        })
    }

    fn set_position(&self, x: f32, y: f32) {
        ACTION_BUFFER.with(|buf| {
            buf.borrow_mut()
                .push(ScriptAction::SetPlayerPosition { x, y });
        });
    }

    fn walk_to(&self, x: f32, y: f32) {
        ACTION_BUFFER.with(|buf| {
            buf.borrow_mut()
                .push(ScriptAction::WalkPlayerTo { x, y });
        });
    }
}

#[pyclass]
struct DrawAPI;

#[pymethods]
impl DrawAPI {
    #[pyo3(signature = (text, x, y, scale=1.0, color=(255, 255, 255, 255)))]
    fn text(&self, text: &str, x: f32, y: f32, scale: f32, color: (u8, u8, u8, u8)) {
        ACTION_BUFFER.with(|buf| {
            buf.borrow_mut().push(ScriptAction::DrawText {
                text: text.to_string(),
                x,
                y,
                scale,
                color,
            });
        });
    }

    #[pyo3(signature = (x, y, w, h, color=(255, 255, 255, 255)))]
    fn rect(&self, x: f32, y: f32, w: f32, h: f32, color: (u8, u8, u8, u8)) {
        ACTION_BUFFER.with(|buf| {
            buf.borrow_mut().push(ScriptAction::DrawRect {
                x,
                y,
                w,
                h,
                color,
            });
        });
    }

    fn clear(&self) {
        ACTION_BUFFER.with(|buf| {
            buf.borrow_mut().push(ScriptAction::ClearDrawing);
        });
    }
}

// ---------------------------------------------------------------------------
// Context object that holds all sub-APIs, plus a top-level log function
// ---------------------------------------------------------------------------

#[pyclass]
struct VirelaiContext;

#[pymethods]
impl VirelaiContext {
    #[getter]
    fn flags(&self) -> FlagsAPI {
        FlagsAPI
    }

    #[getter]
    fn inventory(&self) -> InventoryAPI {
        InventoryAPI
    }

    #[getter]
    fn dialog(&self) -> DialogAPI {
        DialogAPI
    }

    #[getter]
    fn scene(&self) -> SceneAPI {
        SceneAPI
    }

    #[getter]
    fn camera(&self) -> CameraAPI {
        CameraAPI
    }

    #[getter]
    fn audio(&self) -> AudioAPI {
        AudioAPI
    }

    #[getter]
    fn animation(&self) -> AnimationAPI {
        AnimationAPI
    }

    #[getter]
    fn player(&self) -> PlayerAPI {
        PlayerAPI
    }

    #[getter]
    fn draw(&self) -> DrawAPI {
        DrawAPI
    }

    fn log(&self, message: &str) {
        ACTION_BUFFER.with(|buf| {
            buf.borrow_mut().push(ScriptAction::Log {
                message: message.to_string(),
            });
        });
    }
}

// ---------------------------------------------------------------------------
// on_event decorator — Python-side function that registers handlers
// ---------------------------------------------------------------------------

/// Python function: `on_event(event_name)` — returns a decorator.
/// The decorator stores the function reference in PENDING_HANDLERS.
#[pyfunction]
fn on_event(py: Python<'_>, event_name: String) -> PyResult<PyObject> {
    // Build a Python closure: def decorator(func): _register(event_name, func); return func
    let code = c"
def _make_decorator(event_name, register_fn):
    def decorator(func):
        register_fn(event_name, func)
        return func
    return decorator
";
    let locals = PyDict::new(py);
    py.run(code, None, Some(&locals))?;
    let make_decorator = locals.get_item("_make_decorator")?.unwrap();

    // Create a Python callback that pushes to PENDING_HANDLERS
    let register_fn = PyCFunction::new_closure(
        py,
        None,
        None,
        move |args: &Bound<'_, pyo3::types::PyTuple>, _kwargs: Option<&Bound<'_, PyDict>>| -> PyResult<()> {
            let event: String = args.get_item(0)?.extract()?;
            let func: PyObject = args.get_item(1)?.into_pyobject(args.py())?.into_any().unbind();
            PENDING_HANDLERS.with(|handlers| {
                handlers.borrow_mut().push((event, func));
            });
            Ok(())
        },
    )?;

    let decorator = make_decorator.call1((event_name, register_fn))?;
    Ok(decorator.into_pyobject(py)?.into_any().unbind())
}

// ---------------------------------------------------------------------------
// Log function exposed at module level: virelai.log(message)
// ---------------------------------------------------------------------------

#[pyfunction]
fn log_message(message: &str) {
    ACTION_BUFFER.with(|buf| {
        buf.borrow_mut().push(ScriptAction::Log {
            message: message.to_string(),
        });
    });
}

// ---------------------------------------------------------------------------
// PyO3Runtime
// ---------------------------------------------------------------------------

/// Entry for a registered Python event handler.
struct PyHandlerEntry {
    event_name: String,
    script_path: String,
    handler_name: String,
    callback: PyObject,
}

/// PyO3-backed ScriptRuntime using CPython.
pub struct PyO3Runtime {
    registry: HandlerRegistry,
    py_handlers: Vec<PyHandlerEntry>,
    /// Snapshot set externally before dispatch_event, consumed during dispatch.
    current_snapshot: Option<EngineContextSnapshot>,
}

impl PyO3Runtime {
    /// Create a new PyO3Runtime instance. Initializes the Python interpreter
    /// and installs the `virelai` module.
    pub fn new() -> Result<Self, String> {
        pyo3::prepare_freethreaded_python();

        // Install the virelai module into sys.modules so scripts can `from virelai import ...`
        Python::with_gil(|py| {
            Self::install_virelai_module(py)
        }).map_err(|e| format!("Failed to initialize virelai Python module: {}", e))?;

        Ok(Self {
            registry: HandlerRegistry::new(),
            py_handlers: Vec::new(),
            current_snapshot: None,
        })
    }

    /// Set the engine context snapshot for the next dispatch_event call.
    pub fn set_snapshot(&mut self, snapshot: EngineContextSnapshot) {
        self.current_snapshot = Some(snapshot);
    }

    fn install_virelai_module(py: Python<'_>) -> PyResult<()> {
        let module = PyModule::new(py, "virelai")?;

        // ctx object
        let ctx = Py::new(py, VirelaiContext)?;
        module.add("ctx", ctx)?;

        // on_event decorator
        let on_event_fn = wrap_pyfunction!(on_event, &module)?;
        module.add_function(on_event_fn)?;

        // Top-level log function
        let log_fn = wrap_pyfunction!(log_message, &module)?;
        module.add("log", log_fn)?;

        // Insert into sys.modules
        let sys = py.import("sys")?;
        let modules: Bound<'_, PyDict> = sys.getattr("modules")?.downcast_into()?;
        modules.set_item("virelai", module)?;

        Ok(())
    }

    /// Convert EventData fields to a Python dict.
    fn event_data_to_dict<'py>(py: Python<'py>, event_data: &EventData) -> PyResult<Bound<'py, PyDict>> {
        let dict = PyDict::new(py);
        dict.set_item("event_name", &event_data.event_name)?;
        for (key, value) in &event_data.fields {
            match value {
                EventValue::String(s) => dict.set_item(key, s)?,
                EventValue::Bool(b) => dict.set_item(key, b)?,
                EventValue::Int(i) => dict.set_item(key, i)?,
                EventValue::Float(f) => dict.set_item(key, f)?,
            }
        }
        Ok(dict)
    }
}

impl ScriptRuntime for PyO3Runtime {
    fn load_script(&mut self, path: &Path) -> Result<(), String> {
        let code = std::fs::read_to_string(path)
            .map_err(|e| format!("Failed to read script {}: {}", path.display(), e))?;

        let path_str = path.to_string_lossy().to_string();

        // Clear pending handlers before execution
        PENDING_HANDLERS.with(|h| h.borrow_mut().clear());

        Python::with_gil(|py| {
            // Execute the script code — @on_event decorators will fire and populate PENDING_HANDLERS
            let file_name = path.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("<unknown>");

            let c_code = CString::new(code.as_str())
                .map_err(|e| format!("Script contains null byte: {}", e))?;
            py.run(&c_code, None, None)
                .map_err(|e| {
                    let tb = e.traceback(py)
                        .map(|tb| format!("\n{}", tb.format().unwrap_or_default()))
                        .unwrap_or_default();
                    format!("Error in {}: {}{}", file_name, e, tb)
                })?;

            // Drain pending handlers registered by @on_event decorators
            let pending = PENDING_HANDLERS.with(|h| h.borrow_mut().drain(..).collect::<Vec<_>>());

            for (event_name, callback) in pending {
                // Try to extract the function name for debugging
                let handler_name = callback
                    .getattr(py, "__name__")
                    .and_then(|n| n.extract::<String>(py))
                    .unwrap_or_else(|_| "<anonymous>".to_string());

                self.registry.register(&event_name, &path_str, &handler_name);
                self.py_handlers.push(PyHandlerEntry {
                    event_name,
                    script_path: path_str.clone(),
                    handler_name,
                    callback,
                });
            }

            Ok(())
        })
    }

    fn reload_script(&mut self, path: &Path) -> Result<(), String> {
        let path_str = path.to_string_lossy().to_string();

        // Remove old handlers for this script
        self.registry.unregister_by_script(&path_str);
        self.py_handlers.retain(|h| h.script_path != path_str);

        // Re-load the script (registers new handlers)
        self.load_script(path)
    }

    fn dispatch_event(&mut self, event_name: &str, event_data: &EventData) -> Vec<ScriptAction> {
        // Set snapshot for API reads
        if let Some(ref snap) = self.current_snapshot {
            SNAPSHOT.with(|s| *s.borrow_mut() = Some(snap.clone()));
        }

        let mut all_actions = Vec::new();

        Python::with_gil(|py| {
            let dict = match Self::event_data_to_dict(py, event_data) {
                Ok(d) => d,
                Err(e) => {
                    log::error!("Failed to build event dict: {}", e);
                    return;
                }
            };

            // Collect handler indices that match this event (avoids borrow issues)
            let matching_indices: Vec<usize> = self.py_handlers
                .iter()
                .enumerate()
                .filter(|(_, h)| h.event_name == event_name)
                .map(|(i, _)| i)
                .collect();

            for idx in matching_indices {
                // Clear action buffer before each handler
                ACTION_BUFFER.with(|b| b.borrow_mut().clear());

                let handler = &self.py_handlers[idx];
                let result = handler.callback.call1(py, (&dict,));

                match result {
                    Ok(_) => {
                        // Collect actions from this handler
                        let handler_actions = ACTION_BUFFER.with(|b| b.borrow_mut().drain(..).collect::<Vec<_>>());
                        all_actions.extend(handler_actions);
                    }
                    Err(e) => {
                        // Discard this handler's actions, log error, continue
                        ACTION_BUFFER.with(|b| b.borrow_mut().clear());
                        let tb = e.traceback(py)
                            .map(|tb| format!("\n{}", tb.format().unwrap_or_default()))
                            .unwrap_or_default();
                        log::error!(
                            "Exception in handler {}() for '{}': {}{}",
                            handler.handler_name,
                            event_name,
                            e,
                            tb
                        );
                    }
                }
            }
        });

        // Clear snapshot
        SNAPSHOT.with(|s| *s.borrow_mut() = None);

        all_actions
    }

    fn evaluate(&mut self, code: &str) -> Result<String, String> {
        // Set snapshot if available
        if let Some(ref snap) = self.current_snapshot {
            SNAPSHOT.with(|s| *s.borrow_mut() = Some(snap.clone()));
        }

        let result = Python::with_gil(|py| {
            let c_code = CString::new(code)
                .map_err(|e| format!("Code contains null byte: {}", e))?;
            let result = py.eval(&c_code, None, None)
                .map_err(|e| format!("{}", e))?;
            result.repr()
                .map(|r| r.to_string())
                .map_err(|e| format!("{}", e))
        });

        SNAPSHOT.with(|s| *s.borrow_mut() = None);
        result
    }

    fn execute(&mut self, code: &str) -> Result<Vec<ScriptAction>, String> {
        // Set snapshot if available
        if let Some(ref snap) = self.current_snapshot {
            SNAPSHOT.with(|s| *s.borrow_mut() = Some(snap.clone()));
        }

        // Clear action buffer
        ACTION_BUFFER.with(|b| b.borrow_mut().clear());

        let result = Python::with_gil(|py| {
            let c_code = CString::new(code)
                .map_err(|e| format!("Code contains null byte: {}", e))?;
            py.run(&c_code, None, None)
                .map_err(|e| format!("{}", e))
        });

        let actions = ACTION_BUFFER.with(|b| b.borrow_mut().drain(..).collect());
        SNAPSHOT.with(|s| *s.borrow_mut() = None);

        result.map(|_| actions)
    }

    fn registered_handlers(&self) -> Vec<(String, String)> {
        self.registry
            .list_handlers()
            .into_iter()
            .map(|(event, script, _handler)| (event, script))
            .collect()
    }
}

// PyO3Runtime is Send because all Python objects are accessed only within
// Python::with_gil blocks on the main thread. The PyObject handles are
// Send in PyO3 0.23+.

// ---------------------------------------------------------------------------
// Public free functions for setting/clearing the thread-local snapshot
// ---------------------------------------------------------------------------

/// Set the engine context snapshot in thread-local storage for Python API access.
/// Call this before dispatching events or executing Python code from the game loop.
pub fn set_snapshot(snapshot: EngineContextSnapshot) {
    SNAPSHOT.with(|s| *s.borrow_mut() = Some(snapshot));
}

/// Clear the engine context snapshot from thread-local storage.
/// Call this after dispatching events or executing Python code from the game loop.
pub fn clear_snapshot() {
    SNAPSHOT.with(|s| *s.borrow_mut() = None);
}
