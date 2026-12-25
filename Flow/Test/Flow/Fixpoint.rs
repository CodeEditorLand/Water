//! # Flow::Test::Flow::Fixpoint: Fixpoint tests

//! ## Contract
//!
//! - Declares `Stable_Fixpoint_Stops_When_Digest_Repeats`,
//!   `Max_Passes_Caps_Without_Stable`, `Offline_Passes_Carry_No_Live_Marker`,
//!   `Live_Refuses_When_Probe_Is_Missing`,
//!   `Changed_Digest_Tracks_Policy_Changes`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Fixpoint/Stable_Fixpoint_Stops_When_Digest_Repeats.rs"]
pub mod Stable_Fixpoint_Stops_When_Digest_Repeats;

#[path = "Fixpoint/Max_Passes_Caps_Without_Stable.rs"]
pub mod Max_Passes_Caps_Without_Stable;

#[path = "Fixpoint/Offline_Passes_Carry_No_Live_Marker.rs"]
pub mod Offline_Passes_Carry_No_Live_Marker;

#[path = "Fixpoint/Live_Refuses_When_Probe_Is_Missing.rs"]
pub mod Live_Refuses_When_Probe_Is_Missing;

#[path = "Fixpoint/Changed_Digest_Tracks_Policy_Changes.rs"]
pub mod Changed_Digest_Tracks_Policy_Changes;
