//! # Shock::Probe::Attach::ResumeTimeout: resume request timeout
//!
//! ## Contract
//!
//! - `Const`: the 5-second timeout for the post-attach
//!   `Runtime.runIfWaitingForDebugger` request.
//!
//! ## Limits
//!
//! - Fixed duration; a resume failure or timeout is ignored by `Attach`.

/// Timeout for the post-attach `Runtime.runIfWaitingForDebugger` request.
pub(super) const Const:std::time::Duration =
	std::time::Duration::from_secs(5);
