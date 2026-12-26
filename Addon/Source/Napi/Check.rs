//! # Addon::Napi::Check: napi status to Result
//!
//! ## Contract
//!
//! - `Fn(Status:napi_status) -> napi::Result<()>`: returns `Ok(())` for
//!   `napi_ok` and `Err` with reason `napi status <Status>` otherwise.
//! - Refuses any status other than `napi_ok` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Only translates the status; it does not inspect or release napi resources.

/// Converts a napi status into a result.
pub fn Fn(Status:napi::sys::napi_status) -> napi::Result<()> {

	if Status == napi::sys::Status::napi_ok {
		Ok(())
	} else {
		Err(napi::Error::from_reason(format!("napi status {}", Status)))
	}
}
