//! # Events::Ring::Armed: the probe switch (silent until switched on)
//!
//! ## Contract
//!
//! - `Flag::Const: AtomicBool` is `false` by default: hooks may be installed,
//!   but the probe record path ignores calls until `Set::Fn(true)`.
//! - `Set::Fn(Enabled:bool)`: stores `Enabled` with `SeqCst` ordering.
//! - `Get::Fn() -> bool`: loads the flag with `SeqCst` ordering.
//!
//! ## Limits
//!
//! - A plain atomic flag; it installs or removes no hooks and never fails.

mod Flag;

pub mod Get;

pub mod Set;
