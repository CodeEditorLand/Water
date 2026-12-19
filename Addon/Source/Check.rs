//! # Addon::Check: napi status to Result
//!
//! ## What this is
//!
//! Converts a `napi_status` into `Ok(())` or a napi error.
//!
//! ## What it refuses
//!
//! - Any non-`napi_ok` status.

/// Converts a napi status into a result.
pub fn Fn(Status:napi::sys::napi_status) -> napi::Result<()> {
	if Status == napi::sys::Status::napi_ok {
		Ok(())
	} else {
		Err(napi::Error::from_reason(format!("napi status {}", Status)))
	}
}
