//! # Events::Record::Row: one observed call
//!
//! ## Contract
//!
//! - `Struct` is one observed call: `Port`, `ArgsBytes`, `ResultBytes`,
//!   `DurationMS`, `Error`, `Flow`, the caller `Stack`, `PID`, and the bounded
//!   `Args`/`Result` text samples for parity replay.
//! - `To_Value(&self) -> serde_json::Value`: the wire object with keys `Args`,
//!   `ArgsBytes`, `DurationMS`, `Error`, `Flow`, `PID`, `Port`, `Result`,
//!   `ResultBytes` and `Stack`.
//! - `From_Value(&Value) -> Result<Self, String>`: reads that wire object;
//!   `Flow`/`Args`/`Result` default to empty, `Stack` keeps only its string
//!   items, `ArgsBytes`/`ResultBytes`/`DurationMS`/`PID` default to `0` and
//!   `Error` to `false`.
//! - `To_JSON(&self) -> String`: one JSON object string, `{}` when the
//!   serializer fails.
//! - `From_Value_Observed(&Value) -> Result<Self, String>`: reads a row with
//!   optional `Port` (missing defaults to empty) and strict `Port`/`Stack`
//!   types for observed-event consumers; refuses a non-object row
//!   (`Row_Not_Object`), non-string `Port` (`Row_Port_Not_String`) and
//!   non-array/non-null `Stack` (`Row_Stack_Not_Array`).
//! - `From_JSON(Text:&str) -> Result<Self, String>`: parses one JSON object
//!   string and reads it through `From_Value`.
//! - Refuses `From_Value` when `Port` is missing or not a string
//!   (`Row_Port_Missing`), and `From_JSON` when the text is not JSON
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `From_Value` defaults every field except `Port`; a mistyped field is not
//!   reported.
//! - The numeric fields are `u64`; a JSON value above `u64::MAX` or not an
//!   unsigned integer defaults to `0`.
//! - `Stack` drops non-string items without notice.

pub mod From_JSON;

pub mod From_Value;

pub mod From_Value_Observed;

pub mod To_JSON;

pub mod To_Value;

/// One observed call.
#[derive(Clone, Debug)]
pub struct Struct {

	/// Port id.
	pub Port:String,

	/// Size of the arguments in bytes.
	pub ArgsBytes:u64,

	/// Size of the result in bytes.
	pub ResultBytes:u64,

	/// Duration in milliseconds.
	pub DurationMS:u64,

	/// Whether the call failed.
	pub Error:bool,

	/// Flow id.
	pub Flow:String,

	/// Caller stack (port ids, outermost first).
	pub Stack:Vec<String>,

	/// Process id.
	pub PID:u64,

	/// Bounded JSON text sample of the arguments (empty when not sampled).
	pub Args:String,

	/// Bounded JSON text sample of the result (empty when not sampled).
	pub Result:String,
}
