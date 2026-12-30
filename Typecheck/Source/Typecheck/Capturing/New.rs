//! # Typecheck::Typecheck::Capturing::New: create a capturing system
//!
//! ## Contract
//!
//! - `Struct::New() -> Struct`: creates a capturing system with an empty
//!   diagnostic store and a sink that records each diagnostic through
//!   `Record::Fn`.
//!
//! ## Limits
//!
//! - Delegates to `sys::new_system()`; tsrs keeps process-wide state.

impl Struct {

	/// Creates a capturing system with an empty diagnostic store.
	pub(in crate::Typecheck) fn New() -> Self {
		let Collected = Arc::new(Mutex::new(Vec::new()));

		let Target = Arc::clone(&Collected);

		let Sink:super::super::Sink::Type = Box::new(move |Diagnostic| {
			Target
				.lock()
				.unwrap_or_else(Hosted::Poison::Recover::Fn)
				.push(super::super::Record::Fn(&Diagnostic));
		});

		Self { Inner:sys::new_system(), Collected, Sink }
	}
}

use std::sync::{Arc, Mutex};

use Syntactic::TypeScript::Oxc::Tsrs::Execute::sys;

use super::Struct;
