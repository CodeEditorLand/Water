//! # Shock::Switch: toggle the probe switch in a target
//!
//! ## What this is
//!
//! Evaluates `Script::Switch::Text` and calls it with `"on"` or `"off"` via
//! `Runtime.callFunctionOn` (no JavaScript built in Rust). `Multi` switches
//! every target concurrently, preserving target order; a per-target failure is
//! encoded with `Shock::Failure::Text` (`Error:<message>`) and the batch
//! continues.
//!
//! ## What it refuses
//!
//! - `Bad_Mode` when `Mode` is neither `"on"` nor `"off"`.
//! - Connect or evaluation failures (per target in `Multi`).

/// Switches the probe in `Target` on or off.
pub async fn Fn(Target:&str, Mode:&str) -> Result<String, String> {
	if Mode != "on" && Mode != "off" {
		return Err("Bad_Mode".into());
	}

	let mut Stream = crate::Shock::Connect::Fn(Target).await?;

	crate::Shock::Call::Fn(&mut Stream, Script::Switch::Text, Mode).await
}

/// Switches the probe in every target concurrently, preserving target order.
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

#[cfg(test)]
mod Tests {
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

	#[test]
	fn Compiled_Script_Calls_Arm() {
		assert!(Script::Switch::Text.contains("__WaterNative"));

		assert!(Script::Switch::Text.contains("arm"));
	}
}
