//! # Addon::Store::Ledger::Tests::Support::Row: the recorded row fixture

/// Builds a recorded row for `Port` with deterministic sizes and one stack
/// frame.
pub(in super::super) fn Fn(Port:&str) -> Events::Record::Row::Struct {

	Events::Record::Row::Struct {
		Args:String::new(),

		ArgsBytes:4,

		DurationMS:1,

		Error:false,

		Flow:"flow".to_string(),

		PID:std::process::id() as u64,

		Port:Port.to_string(),

		Result:String::new(),

		ResultBytes:8,

		Stack:vec!["A".to_string()],
	}
}
