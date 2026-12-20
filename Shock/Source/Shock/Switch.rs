//! # Shock::Switch: toggle the probe switch in a target
//!
//! ## Contract
//!
//! - `Fn(<Target>, <Mode>) -> Result<String, String>`: connects to `<Target>`
//!   and calls `Script::Switch::Text` with `<Mode>` through `Call::Fn`. When
//!   `<Mode>` is `"on"` the compiled script also records one `CDP/switch` row
//!   carrying the target `Flow`/`PID` so CDP-driven activation is evidenced in
//!   the drained events; a record failure surfaces as a call failure instead of
//!   being swallowed.
//! - `Multi(<Target>, <Mode>) -> Result<Vec<(String, String)>, String>`: trims
//!   and drops blank targets, switches every target concurrently, and returns
//!   `(target, outcome)` pairs in target order.
//! - `MUST` build no JavaScript in Rust: the compiled script and mode are
//!   passed verbatim.
//! - `MUST` encode a per-target failure in `Multi` with `Failure::Text`
//!   (`Error:<message>`) and continue the batch.
//! - Refuses `<Mode>` other than `"on"` or `"off"` (`Bad_Mode`) in both
//!   entries, and connect or call failures (mechanism: `Result` / `match`).
//!
//! ## Limits
//!
//! - `Multi` always returns `Ok` after mode validation: per-target failures are
//!   returned in the pairs.
//! - Blank target entries are filtered out, so `Multi` output can be shorter
//!   than the input slice.
//! - The script call is not awaited for a promise result.
//!
//! Cohesive mechanism: `Fn` and `Multi` share mode validation and `Multi`
//! calls `Fn`; splitting them would duplicate the mode contract.

/// Switches the probe in `Target` on or off.
///
/// # Errors
///
/// Returns `Bad_Mode` when `<Mode>` is neither `"on"` nor `"off"`, or a
/// connect or call failure.
pub async fn Fn(Target:&str, Mode:&str) -> Result<String, String> {

	if Mode != "on" && Mode != "off" {
		return Err("Bad_Mode".into());
	}

	let mut Stream = crate::Shock::Connect::Fn(Target).await?;

	crate::Shock::Call::Fn(&mut Stream, Script::Switch::Text, Mode).await
}

/// Switches the probe in every target concurrently, preserving target order.
///
/// # Errors
///
/// Returns `Bad_Mode` when `<Mode>` is neither `"on"` nor `"off"`; per-target
/// connect or call failures are returned in the pairs instead.
pub async fn Multi(
	Target:&[String],

	Mode:&str,
) -> Result<Vec<(String, String)>, String> {

	if Mode != "on" && Mode != "off" {
		return Err("Bad_Mode".into());
	}

	let Trimmed:Vec<&str> = Target
		.iter()
		.map(|Target| Target.trim())
		.filter(|Target| !Target.is_empty())
		.collect();

	let Futures = Trimmed.iter().map(|Target| {
		let Target = *Target;

		async move {
			let Outcome = match Fn(Target, Mode).await {
				Ok(Value) => Value,

				Err(Error) => crate::Shock::Failure::Text(&Error),
			};

			(Target.to_string(), Outcome)
		}
	});

	Ok(futures_util::future::join_all(Futures).await)
}

/// Checks mode validation, per-target failure isolation and the compiled
/// script.
#[cfg(test)]
mod Tests {
	/// Asserts both entries refuse a mode other than `"on"` or `"off"`.
	#[tokio::test]
	async fn Refuses_Bad_Mode() {
		assert_eq!(
			crate::Shock::Switch::Fn("127.0.0.1:1", "maybe").await.unwrap_err(),

			"Bad_Mode"
		);

		assert_eq!(
			crate::Shock::Switch::Multi(&["127.0.0.1:1".into()], "maybe")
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

		let Out = crate::Shock::Switch::Multi(&Target, "on").await.unwrap();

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

		let Outcome = crate::Shock::Switch::Fn(&URL, "on").await.unwrap();

		assert_eq!(Outcome, "on");

		let Seen = Server.await.unwrap();

		let First = Tabular::JSON::Parse(&Seen[0]).unwrap();

		assert_eq!(
			First.get("method").and_then(|Item| Item.as_str()),

			Some("Runtime.evaluate")
		);

		assert_eq!(
			First.pointer("/params/expression").and_then(|Item| Item.as_str()),

			Some(Script::Switch::Text)
		);

		let Second = Tabular::JSON::Parse(&Seen[1]).unwrap();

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
