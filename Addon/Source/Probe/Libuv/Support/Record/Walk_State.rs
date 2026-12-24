//! # Addon::Probe::Libuv::Support::Record::Walk_State: state shared with uv_walk

use super::Symbols::Struct as Symbols;

/// State shared with the `uv_walk` callback.
pub(in crate::Probe::Libuv) struct Struct {
	pub(in crate::Probe::Libuv) Symbols:Symbols,

	pub(in crate::Probe::Libuv) Handles:Vec<String>,
}
