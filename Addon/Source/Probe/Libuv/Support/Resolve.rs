//! # Addon::Probe::Libuv::Support::Resolve: libuv symbol table resolution

/// Resolves the libuv symbol table once per process.
pub(in crate::Probe::Libuv) fn Fn() -> Option<Symbols> {

	static Resolved:OnceLock<Option<Symbols>> = OnceLock::new();

	*Resolved.get_or_init(|| {
		#[cfg(unix)]
		{
			let Handle =
				unsafe { Dlopen::dlopen(std::ptr::null(), Rtl_Now::Const) };

			if Handle.is_null() {
				return None;
			}

			Some(Symbols {
				DefaultLoop:unsafe { Symbol::Fn(Handle, "uv_default_loop") }?,

				Walk:unsafe { Symbol::Fn(Handle, "uv_walk") }?,

				GetType:unsafe { Symbol::Fn(Handle, "uv_handle_get_type") }?,

				TypeName:unsafe { Symbol::Fn(Handle, "uv_handle_type_name") }?,

				IsClosing:unsafe { Symbol::Fn(Handle, "uv_is_closing") }?,

				LoopAlive:unsafe { Symbol::Fn(Handle, "uv_loop_alive") }?,

				LoopNow:unsafe { Symbol::Fn(Handle, "uv_now") }?,
			})
		}

		#[cfg(not(unix))]
		{
			None
		}
	})
}

use std::sync::OnceLock;

#[cfg(unix)]
use super::Constant::Rtl_Now;

#[cfg(unix)]
use super::Ffi::{Dlopen, Symbol};

use super::Record::Symbols::Struct as Symbols;
