//! # Shock::Multi: attach to several targets
//!
//! ## Contract
//!
//! - `Fn(<Target>, <WaterDir>, <ProbePath>) -> Result<Vec<(String, String)>,
//!   String>`: trims and drops empty targets, `Attach`es each concurrently (one
//!   task per target), and returns `(target, outcome)` pairs in target order.
//! - `MUST` encode a failed target with `Failure::Text` (`Error:<message>`) and
//!   continue the batch.
//!
//! ## Limits
//!
//! - Always returns `Ok`: per-target failures are returned in the pairs, not as
//!   `Err`.
//! - Blank target entries are filtered out, so the output can be shorter than
//!   the input slice.

/// Attaches to every target concurrently, preserving target order.
pub async fn Fn(
	Target:&[String],

	WaterDir:&std::path::Path,

	ProbePath:&str,
) -> Result<Vec<(String, String)>, String> {

	let Trimmed:Vec<&str> = Target
		.iter()
		.map(|Target| Target.trim())
		.filter(|Target| !Target.is_empty())
		.collect();

	let Futures = Trimmed.iter().map(|Target| {
		let Target = *Target;

		async move {
			let Outcome =
				match crate::Shock::Attach::Fn(Target, WaterDir, ProbePath)
					.await
				{
					Ok(Value) => Value,

					Err(Error) => crate::Shock::Failure::Text(&Error),
				};

			(Target.to_string(), Outcome)
		}
	});

	Ok(futures_util::future::join_all(Futures).await)
}

/// Checks that one failed target does not abort a batch.
#[cfg(test)]
mod Tests {
	/// Asserts both targets appear in order and each failed outcome starts
	/// with `Error:`.
	#[tokio::test]
	async fn Failed_Target_Does_Not_Abort_Batch() {
		let Target:Vec<String> =
			vec!["127.0.0.1:1".into(), "127.0.0.1:2".into()];

		let Out = crate::Shock::Multi::Fn(
			&Target,

			std::path::Path::new("."),

			"probe.node",
		)
		.await
		.unwrap();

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
}
