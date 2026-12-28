//! # Addon::Probe::Libuv::Snapshot: one collected libuv loop snapshot
//!
//! ## Contract
//!
//! - `Struct`: one collected libuv loop snapshot: `Available` (true when libuv
//!   symbols resolved and the loop was walked), `Handles` (collected handle
//!   type names, at most `Max_Handles::Const`), `Alive` (true when
//!   `uv_loop_alive` reported pending work) and `Now` (loop time in
//!   milliseconds from `uv_now`).
//!
//! ## Limits
//!
//! - A plain record; `Collect` owns the snapshot.

/// One collected libuv loop snapshot.
pub struct Struct {

	/// True when libuv symbols resolved and the loop was walked.
	pub Available:bool,

	/// Collected handle type names (at most `Max_Handles::Const`).
	pub Handles:Vec<String>,

	/// True when `uv_loop_alive` reported pending work.
	pub Alive:bool,

	/// Loop time in milliseconds from `uv_now`.
	pub Now:u64,
}
