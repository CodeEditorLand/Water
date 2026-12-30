//! # Shock::Probe::Switch: toggle the probe switch in a target
//!
//! ## Contract
//!
//! - `Fn::Fn(<Target>, <Mode>) -> Result<String, String>`: connects to
//!   `<Target>` and calls `Script::Switch::Text` with `<Mode>` through
//!   `Call::Fn`. When `<Mode>` is `"on"` the compiled script also records one
//!   `CDP/switch` row carrying the target `Flow`/`PID` so CDP-driven activation
//!   is evidenced in the drained events; a record failure surfaces as a call
//!   failure instead of being swallowed.
//! - `Multi::Fn(<Target>, <Mode>) -> Result<Vec<(String, String)>, String>`:
//!   trims and drops blank targets, switches every target concurrently, and
//!   returns `(target, outcome)` pairs in target order.
//! - `MUST` build no JavaScript in Rust: the compiled script and mode are
//!   passed verbatim.
//! - `MUST` encode a per-target failure in `Multi::Fn` with `Failure::Text`
//!   (`Error:<message>`) and continue the batch.
//! - Refuses `<Mode>` other than `"on"` or `"off"` (`Bad_Mode`) in both
//!   entries, and connect or call failures (mechanism: `Result` / `match`).
//!
//! ## Limits
//!
//! - `Multi::Fn` always returns `Ok` after mode validation: per-target failures
//!   are returned in the pairs.
//! - Blank target entries are filtered out, so `Multi::Fn` output can be
//!   shorter than the input slice.
//! - The script call is not awaited for a promise result.
//!
//! Cohesive mechanism: `Fn::Fn` and `Multi::Fn` are leaves under `Switch`;
//! `ValidateMode::Fn` owns the shared mode check and `Multi::Fn` calls
//! `Fn::Fn`.

pub mod Fn;

pub mod Multi;

mod ValidateMode;

/// Checks mode validation, per-target failure isolation and the compiled
/// script.
#[cfg(test)]
mod Tests {
	/// Asserts both entries refuse a mode other than `"on"` or `"off"`.
	#[tokio::test]
	async fn Refuses_Bad_Mode() {
		assert_eq!(
			crate::Shock::Switch::Fn::Fn("127.0.0.1:1", "maybe")
				.await
				.unwrap_err(),

			"Bad_Mode"
		);

		assert_eq!(
			crate::Shock::Switch::Multi::Fn(&["127.0.0.1:1".into()], "maybe")
				.await
				.unwrap_err(),

			"Bad_Mode"
		);
	}

	/// Asserts a failed target does not abort the batch and outcomes start
	/// with `Error:`.
	#[tokio::test]
	async fn Failed_Target_Does_Not_Abort_Batch() {
		let Target:Vec<String> =
			vec!["127.0.0.1:1".into(), "127.0.0.1:2".into()];

		let Out = crate::Shock::Switch::Multi::Fn(&Target, "on").await.unwrap();

		assert_eq!(Out.len(), 2);

		assert_eq!(Out[0].0, "127.0.0.1:1");

		assert_eq!(Out[1].0, "127.0.0.1:2");

		assert!(
			Out[0].1.starts_with("Error:"),

			"unexpected outcome: {}",

			Out[0].1
		);

		assert!(
			Out[1].1.starts_with("Error:"),

			"unexpected outcome: {}",

			Out[1].1
		);
	}

	/// Asserts the compiled switch script names `__WaterNative`, `arm` and the
	/// `CDP/switch` record path.
	#[test]
	fn Compiled_Script_Calls_Arm() {
		assert!(Script::Switch::Text.contains("__WaterNative"));

		assert!(Script::Switch::Text.contains("arm"));

		assert!(Script::Switch::Text.contains("CDP/switch"));

		assert!(Script::Switch::Text.contains("record"));
	}

	/// Asserts switching a target sends the compiled switch script and mode
	/// over CDP so the target records `CDP/switch`.
	#[tokio::test]
	async fn Sends_Compiled_Script_And_Mode_Over_CDP() {
		let (URL, Server) = crate::Shock::Request::TestSupport::Serve(vec![
			r#"{"id":1,"result":{"result":{"objectId":"obj-1"}}}"#.into(),

			r#"{"id":2,"result":{"result":{"value":"on"}}}"#.into(),
		])
		.await;

		assert_eq!(
			crate::Shock::Switch::Fn::Fn(&URL, "on").await.unwrap(),

			"on"
		);

		let Seen = Server.await.unwrap();

		let First = Tabular::Record::JSON::Decode::Parse::Fn(&Seen[0]).unwrap();

		assert_eq!(
			First.get("method").and_then(|Item| Item.as_str()),

			Some("Runtime.evaluate")
		);

		assert_eq!(
			First.pointer("/params/expression").and_then(|Item| Item.as_str()),

			Some(Script::Switch::Text)
		);

		let Second =
			Tabular::Record::JSON::Decode::Parse::Fn(&Seen[1]).unwrap();

		assert_eq!(
			Second.get("method").and_then(|Item| Item.as_str()),

			Some("Runtime.callFunctionOn")
		);

		assert_eq!(
			Second
				.pointer("/params/functionDeclaration")
				.and_then(|Item| Item.as_str()),

			Some(Script::Call::Text)
		);

		assert_eq!(
			Second
				.pointer("/params/arguments/0/value")
				.and_then(|Item| Item.as_str()),

			Some("on")
		);
	}
}
