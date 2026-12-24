//! # Events::Ring::Store::Instance: the process-wide store cell
//!
//! ## Contract
//!
//! - `Const: OnceLock<Mutex<State::Struct>>`: the one process-wide store,
//!   initialised on first access.
//!
//! ## Limits
//!
//! - An empty cell; `Store::Fn` initialises it.

/// The process-wide store, initialised on first access.
pub(super) static Const:OnceLock<Mutex<super::State::Struct>> =
	OnceLock::new();

use std::sync::{Mutex, OnceLock};
