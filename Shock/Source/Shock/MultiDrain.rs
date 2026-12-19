//! # Shock::MultiDrain: drain several targets
//!
//! ## What this is
//!
//! `Drain` each target in order, returning `(target, json)` pairs. A failure
//! on one target is encoded with `Shock::Failure::JSON`
//! (`{"error":"<message>"}`) and the batch continues; successful entries stay
//! JSON arrays of events.
//!
//! ## What it refuses
//!
//! - Nothing at the batch level: per-target failures are returned in the pairs.

/// Drains every target.
pub async fn Fn(Targets:&[String]) -> Result<Vec<(String, String)>, String> {
	let mut Out:Vec<(String, String)> = Vec::new();

	for Target in Targets.iter() {
		let Trimmed = Target.trim();

		if Trimmed.is_empty() {
			continue;
		}

		let Outcome = match crate::Shock::Drain::Fn(Trimmed).await {
			Ok(Value) => Value,

			Err(Error) => crate::Shock::Failure::JSON(&Error),
		};

		Out.push((Trimmed.to_string(), Outcome));
	}

	Ok(Out)
}

#[cfg(test)]
mod Tests {
	#[tokio::test]
	async fn Failed_Target_Does_Not_Abort_Batch() {
		let Targets:Vec<String> =
			vec!["127.0.0.1:1".into(), "127.0.0.1:2".into()];

		let Out = crate::Shock::MultiDrain::Fn(&Targets).await.unwrap();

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
