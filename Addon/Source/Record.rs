//! # Addon::Record: the `record` napi export
//!
//! ## What this is
//!
//! Pushes one row into the in-memory `Events` ring, forwards it to the live
//! socket when `WATER_EVENTS_SOCK` is set (best-effort), and appends it to
//! the durable `Events::Durable::Store` when one is open; the probe calls it
//! on every observed call.
//!
//! ## What it refuses
//!
//! - A poisoned ring or a failed durable append: returned as a typed napi
//!   error (`Events_Append_Failed`). A socket write never fails the call.

use napi_derive::napi;

/// Records one observed call in memory.
#[napi(js_name = "record")]
pub fn Fn(
	Port:String,

	ArgsBytes:u32,

	ResultBytes:u32,

	DurationMS:u32,

	Error:bool,

	Flow:String,

	Stack:Vec<String>,

	PID:u32,
) -> napi::Result<()> {
	if !Events::Armed::Get() {
		return Ok(());
	}

	let Row = Events::Row::Struct {
		ArgsBytes,

		DurationMS,

		Error,

		Flow,

		PID,

		Port,

		ResultBytes,

		Stack,
	};

	Events::Push::Fn(Row.clone()).map_err(napi::Error::from_reason)?;

	Events::Live::Send(&Row);

	crate::Ledger::Record(Row).map_err(|Error| {
		napi::Error::from_reason(format!("Events_Append_Failed: {}", Error))
	})
}
