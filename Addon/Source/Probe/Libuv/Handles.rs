//! # Addon::Probe::Libuv::Handles: the `uv_handles` napi export
//!
//! ## Contract
//!
//! - `Fn() -> napi::Result<Vec<String>>` (`uv_handles`): returns the collected
//!   handle names, or an empty array when libuv symbols are unavailable.
//!
//! ## Limits
//!
//! - Delegates collection to `Collect::Fn`; never fails.

use napi_derive::napi;

/// Returns the collected handle names, or an empty array when unavailable.
#[napi(js_name = "uv_handles")]
pub fn Fn() -> napi::Result<Vec<String>> { Ok(super::Collect::Fn().Handles) }
