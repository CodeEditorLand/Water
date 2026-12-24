//! # LibraryWater::Measure: observed calls, profiles and pass reports
//!
//! ## Contract
//!
//! - Declares the measurement children: `Event` (one observed call), `Profile`
//!   (measured in/out per port) and `Report` (one loop pass summary).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

/// One observed call.
#[path = "Event.rs"]
pub mod Event;

/// Measured in/out per port.
#[path = "Profile.rs"]
pub mod Profile;

/// One loop pass summary.
#[path = "Report.rs"]
pub mod Report;
