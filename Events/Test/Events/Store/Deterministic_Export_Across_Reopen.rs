//! # Events::Test::Events::Store::Deterministic_Export_Across_Reopen: Deterministic_Export_Across_Reopen
//!
//! ## Contract
//!
//! - Leaf `Store::Deterministic_Export_Across_Reopen` of
//!   `Events::Test::Events`; the parent router contract applies.

#[test]
fn Fn() {

	let Dir = tempfile::tempdir().unwrap();

	let File = Dir.path().join("Events.redb");

	let First_Text;

	{
		let mut Store = Store::Open(&File).unwrap();

		let One =
			Store.Register(&crate::Support::MakeMeta::Fn("target/a")).unwrap();

		let Two =
			Store.Register(&crate::Support::MakeMeta::Fn("target/b")).unwrap();

		Store.Append(Two, &[crate::Support::Row::Fn("Y", 2)]).unwrap();

		Store
			.Append(
				One,

				&[
					crate::Support::Row::Fn("X", 1),

					crate::Support::Row::Fn("Z", 1),
				],
			)
			.unwrap();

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

	assert_eq!(
		First_Text,

		serde_json::to_string(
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
		.unwrap()
	);

	assert_eq!(Reopened.Count_All(), 3);

	assert_eq!(Reopened.Cursor(1), 2);

	assert_eq!(Reopened.Sessions()[0].1.Path, "target/a");

	assert_eq!(Reopened.Sessions()[1].1.Path, "target/b");
}

use Events::{
	Ledger::Durable::{Meta::Struct as Meta, Path, Store::Struct as Store},
	Record::{Row, Serialize},
};
