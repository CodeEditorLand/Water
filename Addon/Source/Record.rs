//! # Addon::Record: the `record` napi export
//!
//! ## What this is
//!
//! Pushes one row into the `Events` store (memory); the probe calls it on
//! every observed call.
//!
//! ## What it refuses
//!
//! - A poisoned store: returned as a napi error.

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
	Pid:u32,
) -> napi::Result<()> {
	if !Events::Armed::Get() {
		return Ok(());
	}

	let Row = Events::Row::Struct {
		Port,
		ArgsBytes,
		ResultBytes,
		DurationMS,
		Error,
		Flow,
		Stack,
		Pid,
	};

	Events::Push::Fn(Row).map_err(napi::Error::from_reason)
}
