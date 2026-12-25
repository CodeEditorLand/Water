//! # Events::Test::Events::Ring::Live_Line_Roundtrips_Pid_Meta_And_Row: Live_Line_Roundtrips_Pid_Meta_And_Row
//!
//! ## Contract
//!
//! - Leaf `Ring::Live_Line_Roundtrips_Pid_Meta_And_Row` of
//!   `Events::Test::Events`; the parent router contract applies.

#[test]
fn Fn() {
	let Meta = crate::Support::MakeMeta::Fn("pid:42");

	let Encoded = ::Events::Socket::Live::Encode::Fn(
		42,
		&Meta,
		&crate::Support::Row::Fn("Live/A", 42),
	);

	assert!(Encoded.ends_with('\n'));

	let (PID, Decoded_Meta, Decoded_Row) =
		::Events::Socket::Live::Decode::Fn(Encoded.trim()).unwrap();

	assert_eq!(PID, 42);

	assert_eq!(Decoded_Meta, Meta);

	assert_eq!(Decoded_Row.Port, "Live/A");

	assert_eq!(Decoded_Row.Stack, vec!["A", "B"]);

	assert!(::Events::Socket::Live::Decode::Fn("not-json").is_err());
}

use ::Events::{
	Ledger::Durable::{Meta::Struct as Meta, Path, Store::Struct as Store},
	Record::{Row, Serialize},
};
