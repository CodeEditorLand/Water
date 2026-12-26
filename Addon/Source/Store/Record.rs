//! # Addon::Store::Record: the `record` napi export
//!
//! ## Contract
//!
//! - `Fn(Port:String, ArgsBytes:u32, ResultBytes:u32, DurationMS:u32,
//!   Error:bool, Flow:String, Stack:Vec<String>, PID:u32, Args:Option<String>,
//!   Result:Option<String>) -> napi::Result<()>`: when `Events::Ring::Armed` is
//!   true, pushes a `Events::Record::Row::Struct` into the in-memory ring,
//!   forwards it to the live socket best-effort, and appends it to the open
//!   durable store. `Args`/`Result` are the bounded text samples used by parity
//!   replay and default to empty when omitted.
//! - `MUST` return `Ok(())` without recording when `Events::Ring::Armed` is
//!   false.
//! - Refuses a failed ring push as a napi error (mechanism: `napi::Result` via
//!   `map_err`).
//! - Refuses a failed durable append with `Events_Append_Failed: <Error>`
//!   (mechanism: `napi::Result` via `map_err`).
//!
//! ## Limits
//!
//! - A socket send never fails the call (`Events::Socket::Live::Send` has no
//!   result).
//! - A durable append failure is reported after the row was already pushed to
//!   the ring and sent live; the call does not roll those back.

/// Records one observed call into the ring, live socket, and open durable
/// store when armed.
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

	Args:Option<String>,

	Result:Option<String>,
) -> napi::Result<()> {

	if !Events::Ring::Armed::Get::Fn() {
		return Ok(());
	}

	let Row = Events::Record::Row::Struct {
		Args:Args.unwrap_or_default(),

		ArgsBytes:ArgsBytes as u64,

		DurationMS:DurationMS as u64,

		Error,

		Flow,

		PID:PID as u64,

		Port,

		Result:Result.unwrap_or_default(),

		ResultBytes:ResultBytes as u64,

		Stack,
	};

	Events::Ring::Push::Fn(Row.clone()).map_err(napi::Error::from_reason)?;

	Events::Socket::Live::Send::Fn(&Row);

	crate::Store::Ledger::Record::Fn(Row).map_err(|Error| {
		napi::Error::from_reason(format!("Events_Append_Failed: {}", Error))
	})
}

use napi_derive::napi;
