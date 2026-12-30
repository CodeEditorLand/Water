//! # Policy::Surface::Policy::Policy: noun alias for the one-call entry point
//!
//! ## Contract
//!
//! - `Fn(<Editor>, <Out>) -> Result<Value, String>`: alias for `Policy::Fn`.
//!
//! ## Limits
//!
//! - Pure delegate; refusals and output are owned by `Policy::Fn`.

/// Alias for `Fn`, for callers that prefer the noun.
///
/// # Errors
///
/// Same as `Fn`.
pub fn Fn(Editor:&Path, Out:&Path) -> Result<Value, String> {

	super::Fn(Editor, Out)
}

use std::path::Path;

use serde_json::Value;
