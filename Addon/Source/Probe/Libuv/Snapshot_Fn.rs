//! # Addon::Probe::Libuv::Snapshot_Fn: the `uv_snapshot` napi export
//!
//! ## Contract
//!
//! - `Fn() -> napi::Result<u32>` (`uv_snapshot`): records one `Libuv/handles`
//!   row through `Native::Record` when armed and returns the number of handles;
//!   unavailable libuv records `unavailable` in the args.
//! - Refuses a ring push, live or durable append failure as a typed napi error
//!   (mechanism: `napi::Result` via `map_err`).
//!
//! ## Limits
//!
//! - Delegates collection to `Collect::Fn` and formatting to `Format::Fn`.

/// Records one `Libuv/handles` row when armed and returns the handle count.
#[napi(js_name = "uv_snapshot")]
pub fn Fn() -> napi::Result<u32> {

	let Current = super::Collect::Fn();

	let Count = Current.Handles.len() as u32;

	let Args = if Current.Available {
		super::Format::Fn(&Current.Handles)
	} else {
		"unavailable".to_string()
	};

	crate::Probe::Native::Record::Fn(
		"Libuv/handles",

		&Args,

		&(if Current.Available {
			format!("alive={},now={}", i32::from(Current.Alive), Current.Now)
		} else {
			String::new()
		}),

		false,
	)
	.map_err(napi::Error::from_reason)?;

	Ok(Count)
}

use napi_derive::napi;
