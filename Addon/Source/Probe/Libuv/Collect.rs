//! # Addon::Probe::Libuv::Collect: collect a bounded loop snapshot
//!
//! ## Contract
//!
//! - `Fn() -> Snapshot::Struct`: resolves the libuv symbols and walks the
//!   default loop, returning up to `Max_Handles::Const` handle type names (closing
//!   handles suffixed `:closing`), whether the loop is alive and `uv_now`; an
//!   unavailable libuv degrades to an unavailable snapshot.
//! - `MUST` degrade to an unavailable snapshot when any libuv symbol is
//!   missing (mechanism: `Option` from `Resolve::Fn`).
//!
//! ## Limits
//!
//! - Walks at most 64 handles and does not open, close or ref any handle.

use super::Snapshot::Struct as Snapshot;
use super::Support::Record::Walk_State::Struct as WalkState;
use super::Support::{Resolve, Walk};

/// Collects a bounded snapshot of the default libuv loop.
pub fn Fn() -> Snapshot {
	let Some(Symbols) = Resolve::Fn() else {
		return Snapshot {
			Available:false,

			Handles:Vec::new(),

			Alive:false,

			Now:0,
		};
	};

	let Loop = unsafe { (Symbols.DefaultLoop)() };

	if Loop.is_null() {
		return Snapshot {
			Available:false,

			Handles:Vec::new(),

			Alive:false,

			Now:0,
		};
	}

	let mut State = WalkState { Symbols, Handles:Vec::new() };

	unsafe {
		(Symbols.Walk)(
			Loop,
			Some(Walk::Fn),
			&mut State as *mut WalkState as *mut std::ffi::c_void,
		)
	};

	let Alive = unsafe { (Symbols.LoopAlive)(Loop) } != 0;

	let Now = unsafe { (Symbols.LoopNow)(Loop) };

	Snapshot { Available:true, Handles:State.Handles, Alive, Now }
}
