//! # Shock::Multi: attach to several targets
//!
//! ## What this is
//!
//! Comma-separated targets (`host:port,host:port`): `Attach` each in order,
//! returning `(target, outcome)` pairs. A failure on one target is encoded
//! with `Shock::Failure::Text` (`Error:<message>`) and the batch continues.
//!
//! ## What it refuses
//!
//! - Nothing at the batch level: per-target failures are returned in the pairs.

/// Attaches to every target.
pub async fn Fn(
	Targets:&[String],

	WaterDir:&std::path::Path,

	ProbePath:&str,
) -> Result<Vec<(String, String)>, String> {
	let mut Out:Vec<(String, String)> = Vec::new();

	for Target in Targets.iter() {
		let Trimmed = Target.trim();

		if Trimmed.is_empty() {
			continue;
		}

		let Outcome = match crate::Shock::Attach::Fn(
			Trimmed, WaterDir, ProbePath,
		)
		.await
		{
			Ok(Value) => Value,

			Err(Error) => crate::Shock::Failure::Text(&Error),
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

		let Out = crate::Shock::Multi::Fn(
			&Targets,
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
