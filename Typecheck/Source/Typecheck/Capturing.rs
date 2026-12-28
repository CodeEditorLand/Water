//! # Typecheck::Typecheck::Capturing: tsrs system that captures diagnostics
//!
//! ## Contract
//!
//! - `Struct`: a `tsrs_execute::tsc::System` that delegates every other method
//!   to the OS system (`Inner`) and collects diagnostics as structured JSON
//!   records through `diagnostic_sink` (`Sink`, `Collected`).
//! - `New`: `Struct::New()` creates a capturing system with an empty diagnostic
//!   store and a sink that pushes `Record::Fn` rows into `Collected`.
//! - `ImplSystem`: delegates `System` methods to `Inner` and returns `Sink`
//!   from `diagnostic_sink`.
//!
//! ## Limits
//!
//! - Leaked once per `Check::Fn` via `Box::leak`; tsrs keeps process-wide
//!   state.

pub(super) mod ImplSystem;

pub(super) mod New;

/// A `tsrs_execute::tsc::System` that delegates to the OS system but collects
/// diagnostics through `diagnostic_sink` as structured JSON records.
pub(super) struct Struct {

	/// The OS system that answers every other `System` method.
	Inner:sys::OsSys,

	/// Records pushed by the diagnostic sink.
	pub(super) Collected:Arc<Mutex<Vec<serde_json::Value>>>,

	/// The sink closure handed to tsrs.
	Sink:super::Sink::Type,
}

use std::sync::{Arc, Mutex};

use Syntactic::TypeScript::Oxc::Tsrs::Execute::sys;
