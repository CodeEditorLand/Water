//! # Emit::Emit::Support::Rows::ShortcutRow: one parity-proven shortcut row
//!
//! ## Contract
//!
//! - `Struct`: one parity-proven shortcut row from `<WaterDir>/Shortcuts.json`:
//!   `Kind` (`handler`, `grammar`, `default` or `pure`) and deterministic
//!   `(Args, Result)` pairs sorted by `Args` then `Result`.
//!
//! ## Limits
//!
//! - A plain record; `Shortcuts_Of` reads it.

/// One parity-proven shortcut row from `<WaterDir>/Shortcuts.json`.
#[derive(Default)]
pub(in super::super::super) struct Struct {

	/// Handler kind (`handler`, `grammar`, `default` or `pure`).
	pub(in super::super::super) Kind:String,

	/// Deterministic `(Args, Result)` pairs sorted by `Args` then `Result`.
	pub(in super::super::super) Entries:BBTreeSet<(String, String)>,
}

use bbtree::unsync::BBTreeSet;
