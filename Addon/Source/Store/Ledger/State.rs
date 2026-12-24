//! # Addon::Store::Ledger::State: the process-wide ledger cell
//!
//! ## Contract
//!
//! - `Const: OnceLock<Mutex<Runtime::Struct>>`: process-wide runtime,
//!   initialized on first use.
//!
//! ## Limits
//!
//! - An empty cell; `Lock::Fn` initializes it.

use std::sync::{Mutex, OnceLock};

/// Process-wide runtime, initialized on first use.
pub(super) static Const:OnceLock<Mutex<super::Runtime::Struct>> =
	OnceLock::new();
