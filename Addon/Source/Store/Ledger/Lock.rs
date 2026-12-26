//! # Addon::Store::Ledger::Lock: lock the process-wide ledger
//!
//! ## Contract
//!
//! - `Fn() -> Result<MutexGuard<'static, Runtime::Struct>, String>`: locks the
//!   process-wide runtime, returning `Ledger_Poisoned` if the mutex is
//!   poisoned.
//!
//! ## Limits
//!
//! - Initializes the empty runtime on first use; no recovery from poison.

/// Locks the process-wide runtime, returning `Ledger_Poisoned` if the mutex is
/// poisoned.
pub(super) fn Fn() -> Result<MutexGuard<'static, super::Runtime::Struct>, String>
{

	super::State::Const
		.get_or_init(|| {
			Mutex::new(super::Runtime::Struct {
				Path:String::new(),
				Session:0,
				Store:None,
			})
		})
		.lock()
		.map_err(|_| "Ledger_Poisoned".to_string())
}

use std::sync::{Mutex, MutexGuard};
