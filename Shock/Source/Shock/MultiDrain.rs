//! # Shock::MultiDrain: drain several targets
//!
//! ## What this is
//!
//! `Drain` each target concurrently (one task per target), returning
//! `(target, json)` pairs in target order. A failure on one target is encoded
//! with `Shock::Failure::JSON` (`{"error":"<message>"}`) and the batch
//! continues; successful entries stay JSON arrays of events.
//!
//! ## What it refuses
//!
//! - Nothing at the batch level: per-target failures are returned in the pairs.

/// Drains every target concurrently, preserving target order.
pub async fn Fn(Target:&[String]) -> Result<Vec<(String, String)>, String> {
	let Trimmed:Vec<&str> = Target
		.iter()
		.map(|Target| Target.trim())
		.filter(|Target| !Target.is_empty())
		.collect();

	let Futures = Trimmed.iter().map(|Target| {
		let Target = *Target;

		async move {
			let Outcome = match crate::Shock::Drain::Fn(Target).await {
				Ok(Value) => Value,

				Err(Error) => crate::Shock::Failure::JSON(&Error),
			};

			(Target.to_string(), Outcome)
		}
	});

	Ok(futures_util::future::join_all(Futures).await)
}

#[cfg(test)]
mod Tests {
	#[tokio::test]
	async fn Failed_Target_Does_Not_Abort_Batch() {
		let Target:Vec<String> =
			vec!["127.0.0.1:1".into(), "127.0.0.1:2".into()];

		let Out = crate::Shock::MultiDrain::Fn(&Target).await.unwrap();

		assert_eq!(Out.len(), 2);

		assert_eq!(Out[0].0, "127.0.0.1:1");

		assert_eq!(Out[1].0, "127.0.0.1:2");

		for (Target, JSONText) in Out.iter() {
			let Value = Tabular::JSON::Parse(JSONText).unwrap();

			assert!(
				Value.get("error").and_then(|Item| Item.as_str()).is_some(),
				"expected error object from {}: {}",
				Target,
				JSONText
			);
		}
	}
}
