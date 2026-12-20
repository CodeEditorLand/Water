//! # Events::Test::Events: durable ledger, cursor, determinism and fallback
//!
//! ## Contract
//!
//! - Covers the durable journal store: `Store::Open`, `Register`, `Append`,
//!   `Rows_Since`, `Take_Since`, `Drain`, `Cursor`, `Count`, `Count_All`,
//!   `Sessions` and `Export`, deterministic export across reopen, cursor and
//!   sequence continuation on reopen, torn-tail recovery, and the
//!   `Session_Unknown` refusal on `Append`.
//! - Covers `Durable::Path`: `WATER_EVENTS_STORE` wins, otherwise
//!   `<WaterDir>/Harness/Events.redb`.
//! - Covers the in-memory ring fallback (`Armed::Set`/`Get`, `Push::Fn`,
//!   `Take::Fn`, `Serialize::Fn`) and the `Live` line codec round-trip with its
//!   `not-json` refusal.
//! - `MUST` fail the test when a rule does not hold (mechanism: `assert!` /
//!   `assert_eq!`).
//!
//! ## Limits
//!
//! - Does not exercise the live socket path (`Live::Send`) or a real probe
//!   process.
//! - The default-path test is skipped when `WATER_EVENTS_STORE` is set in the
//!   environment.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use ::Events::{
	Durable::{Meta, Path, Store},
	Row,
	Serialize,
};

/// Builds a row with fixed sizes and stack for tests.
fn Row(Port:&str, PID:u64) -> Row::Struct {
	Row::Struct {
		Args:String::new(),
		ArgsBytes:10,
		DurationMS:2,
		Error:false,
		Flow:"flow".to_string(),
		PID,
		Port:Port.to_string(),
		Result:String::new(),
		ResultBytes:20,
		Stack:vec!["A".to_string(), "B".to_string()],
	}
}

/// Builds probe session metadata with the given source path.
fn MakeMeta(Path:&str) -> Meta {
	Meta {
		Parser:"probe".to_string(),
		Path:Path.to_string(),
		Revision:"1".to_string(),
	}
}

#[test]
fn Append_Read_Cursor_Count_And_Export() {
	let Dir = tempfile::tempdir().unwrap();

	let File = Dir.path().join("Harness").join("Events.redb");

	let mut Store = Store::Open(&File).unwrap();

	let First = Store.Register(&MakeMeta("pid:1")).unwrap();

	let Second = Store.Register(&MakeMeta("pid:2")).unwrap();

	assert_eq!(First, 1);

	assert_eq!(Second, 2);

	let Seqs = Store.Append(First, &[Row("A", 1), Row("B", 1)]).unwrap();

	assert_eq!(Seqs, vec![0, 1]);

	Store.Append(First, &[Row("C", 1)]).unwrap();

	Store.Append(Second, &[Row("D", 2)]).unwrap();

	assert_eq!(Store.Count(First), 3);

	assert_eq!(Store.Count(Second), 1);

	assert_eq!(Store.Count_All(), 4);

	let Since = Store.Rows_Since(First, 1).unwrap();

	assert_eq!(Since.len(), 2);

	assert_eq!(Since[0].Port, "B");

	assert_eq!(Since[1].Port, "C");

	let (Taken, Next) = Store.Take_Since(First, 0).unwrap();

	assert_eq!(Taken.len(), 3);

	assert_eq!(Next, 3);

	assert_eq!(Store.Cursor(First), 0);

	let Drained = Store.Drain(First).unwrap();

	assert_eq!(Drained.len(), 3);

	assert_eq!(Store.Cursor(First), 3);

	assert!(Store.Drain(First).unwrap().is_empty());

	Store.Append(First, &[Row("E", 1)]).unwrap();

	let More = Store.Drain(First).unwrap();

	assert_eq!(More.len(), 1);

	assert_eq!(More[0].Port, "E");

	assert_eq!(Store.Cursor(First), 4);

	let Export = Store.Export().unwrap();

	let Ports:Vec<&str> =
		Export.iter().map(|Event| Event.Row.Port.as_str()).collect();

	assert_eq!(Ports, vec!["A", "B", "C", "E", "D"]);

	assert_eq!(Export[0].Session, First);

	assert_eq!(Export[0].Seq, 0);

	assert_eq!(Export[4].Session, Second);

	let Sessions = Store.Sessions();

	assert_eq!(Sessions.len(), 2);

	assert_eq!(Sessions[0].1.Path, "pid:1");

	assert_eq!(Sessions[1].1.Path, "pid:2");
}

#[test]
fn Deterministic_Export_Across_Reopen() {
	let Dir = tempfile::tempdir().unwrap();

	let File = Dir.path().join("Events.redb");

	let First_Text;

	{
		let mut Store = Store::Open(&File).unwrap();

		let One = Store.Register(&MakeMeta("target/a")).unwrap();

		let Two = Store.Register(&MakeMeta("target/b")).unwrap();

		Store.Append(Two, &[Row("Y", 2)]).unwrap();

		Store.Append(One, &[Row("X", 1), Row("Z", 1)]).unwrap();

		Store.Drain(One).unwrap();

		First_Text = serde_json::to_string(
			&Store
				.Export()
				.unwrap()
				.iter()
				.map(|Event| {
					serde_json::json!({
						"row": Event.Row.To_Value(),
						"seq": Event.Seq,
						"session": Event.Session
					})
				})
				.collect::<Vec<_>>(),
		)
		.unwrap();
	}

	let Reopened = Store::Open(&File).unwrap();

	let Second_Text = serde_json::to_string(
		&Reopened
			.Export()
			.unwrap()
			.iter()
			.map(|Event| {
				serde_json::json!({
					"row": Event.Row.To_Value(),
					"seq": Event.Seq,
					"session": Event.Session
				})
			})
			.collect::<Vec<_>>(),
	)
	.unwrap();

	assert_eq!(First_Text, Second_Text);

	assert_eq!(Reopened.Count_All(), 3);

	assert_eq!(Reopened.Cursor(1), 2);

	assert_eq!(Reopened.Sessions()[0].1.Path, "target/a");

	assert_eq!(Reopened.Sessions()[1].1.Path, "target/b");
}

#[test]
fn Reopen_Keeps_Session_Events_Cursor_And_Appends_Next_Seq() {
	let Dir = tempfile::tempdir().unwrap();

	let File = Dir.path().join("Events.redb");

	let Session;

	{
		let mut Store = Store::Open(&File).unwrap();

		Session = Store.Register(&MakeMeta("pid:7")).unwrap();

		Store.Append(Session, &[Row("A", 7), Row("B", 7)]).unwrap();

		Store.Drain(Session).unwrap();
	}

	let mut Store = Store::Open(&File).unwrap();

	assert_eq!(Store.Count(Session), 2);

	assert_eq!(Store.Cursor(Session), 2);

	let Seqs = Store.Append(Session, &[Row("C", 7)]).unwrap();

	assert_eq!(Seqs, vec![2]);

	let Drained = Store.Drain(Session).unwrap();

	assert_eq!(Drained.len(), 1);

	assert_eq!(Drained[0].Port, "C");

	let New = Store.Register(&MakeMeta("pid:8")).unwrap();

	assert_eq!(New, Session + 1);
}

#[test]
fn Torn_Tail_Line_Is_Ignored_On_Reopen() {
	let Dir = tempfile::tempdir().unwrap();

	let File = Dir.path().join("Events.redb");

	{
		let mut Store = Store::Open(&File).unwrap();

		let Session = Store.Register(&MakeMeta("pid:1")).unwrap();

		Store.Append(Session, &[Row("A", 1)]).unwrap();
	}

	let mut Text = std::fs::read_to_string(&File).unwrap();

	Text.push_str("{\"op\":\"event\",\"session\":1,\"seq\":99");

	std::fs::write(&File, Text).unwrap();

	let Store = Store::Open(&File).unwrap();

	assert_eq!(Store.Count_All(), 1);

	assert_eq!(Store.Export().unwrap()[0].Row.Port, "A");
}

#[test]
fn Append_Unknown_Session_Is_Refused() {
	let Dir = tempfile::tempdir().unwrap();

	let mut Store = Store::Open(&Dir.path().join("Events.redb")).unwrap();

	assert_eq!(
		Store.Append(99, &[Row("A", 1)]).unwrap_err(),
		"Session_Unknown"
	);
}

#[test]
fn Default_Path_Is_Harness_Events_Redb_Without_Env() {
	let Dir = tempfile::tempdir().unwrap();

	if ::Events::Durable::Env().is_none() {
		assert_eq!(
			Path(Dir.path()),
			Dir.path().join("Harness").join("Events.redb")
		);
	}
}

#[test]
fn In_Memory_Ring_Is_The_Fallback_Without_Store() {
	::Events::Armed::Set(true);

	assert!(::Events::Armed::Get());

	let Row_A = Row("Fallback/A", 3);

	let Row_B = Row("Fallback/B", 3);

	::Events::Push::Fn(Row_A.clone()).unwrap();

	::Events::Push::Fn(Row_B.clone()).unwrap();

	let Rows = ::Events::Take::Fn().unwrap();

	assert_eq!(Rows.len(), 2);

	assert_eq!(Rows[0].Port, "Fallback/A");

	assert_eq!(Rows[1].Port, "Fallback/B");

	let Text = Serialize::Fn(&Rows).unwrap();

	let Parsed:serde_json::Value = serde_json::from_str(&Text).unwrap();

	assert_eq!(Parsed[0]["Port"], "Fallback/A");

	assert_eq!(Parsed[0]["ArgsBytes"], 10);

	assert!(::Events::Take::Fn().unwrap().is_empty());
}

#[test]
fn Live_Line_Roundtrips_Pid_Meta_And_Row() {
	let Meta = MakeMeta("pid:42");

	let Encoded = ::Events::Live::Encode(42, &Meta, &Row("Live/A", 42));

	assert!(Encoded.ends_with('\n'));

	let (PID, Decoded_Meta, Decoded_Row) =
		::Events::Live::Decode(Encoded.trim()).unwrap();

	assert_eq!(PID, 42);

	assert_eq!(Decoded_Meta, Meta);

	assert_eq!(Decoded_Row.Port, "Live/A");

	assert_eq!(Decoded_Row.Stack, vec!["A", "B"]);

	assert!(::Events::Live::Decode("not-json").is_err());
}
