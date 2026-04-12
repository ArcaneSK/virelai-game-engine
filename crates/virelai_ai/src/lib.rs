pub mod backend;
pub mod context;
pub mod validation;
pub mod generation;

// Re-export key types for convenience
pub use backend::{AIBackend, AIError, HttpBackend};
pub use context::{AIContext, AIRequest, DialogTurn};
pub use generation::generate_response;
pub use validation::validate_response;
