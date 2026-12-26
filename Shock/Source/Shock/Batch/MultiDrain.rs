//! # Shock::Batch::MultiDrain: drain several targets
//!
//! ## Contract
//!
//! - `Fn(<Target>) -> Result<Vec<(String, String)>, String>`: trims and drops
//!   blank targets, drains each remaining target concurrently via `Drain::Fn`,
//!   and returns `(target, json)` pairs in target order.
//! - `MUST` encode a failed target with `Failure::JSON`
//!   (`{"error":"<message>"}`) and continue the batch; successful entries stay
//!   JSON arrays of events.
//!
//! ## Limits
//!
//! - Always returns `Ok`: per-target failures are returned in the pairs, not as
//!   `Err`.
//! - Blank target entries are filtered out, so the output can be shorter than
//!   the input slice.

/// Drains every target concurrently, returning `(target, json)` pairs in
/// target order.
pub async fn Fn(Target:&[String]) -> Result<Vec<(String, String)>, String> {

	let Trimmed:Vec<&str> = Target
		.iter()
		.map(|Target| Target.trim())
		.filter(|Target| !Target.is_empty())
		.collect();

	Ok(futures_util::future::join_all(Trimmed.iter().map(|Target| {
		let Target = *Target;

		async move {
			let Outcome = match crate::Shock::Drain::Fn(Target).await {
				Ok(Value) => Value,

				Err(Error) => crate::Shock::Failure::JSON::Fn(&Error),
			};

			(Target.to_string(), Outcome)
		}
	}))
	.await)
}

/// Checks that one failed target does not abort a batch.
#[cfg(test)]
mod Tests {
	/// Asserts both targets appear in order and each failed outcome is a JSON
	/// object carrying an `error` field.
	#[tokio::test]
	async fn Failed_Target_Does_Not_Abort_Batch() {
		let Target:Vec<String> =
			vec!["127.0.0.1:1".into(), "127.0.0.1:2".into()];

		let Out = crate::Shock::MultiDrain::Fn(&Target).await.unwrap();

		assert_eq!(Out.len(), 2);

		assert_eq!(Out[0].0, "127.0.0.1:1");

		assert_eq!(Out[1].0, "127.0.0.1:2");

		for (Target, JSONText) in Out.iter() {
			assert!(
				Tabular::Record::JSON::Decode::Parse::Fn(JSONText)
					.unwrap()
					.get("error")
					.and_then(|Item| Item.as_str())
					.is_some(),

				"expected error object from {}: {}",

				Target,

				JSONText
			);
		}
	}
}
