//! # Harness::Harness::Process::Supervisor::Drain::Drain_Until: Drain Until
//!
//! ## Contract
//!
//! - Leaf `Drain_Until` of `Harness::Harness::Process::Supervisor::Drain`; the
//!   parent router contract applies.

/// Drains every target until events arrive and then go quiet, accumulating
/// each batch because `Shock::Shock::Drain` clears the store.
pub(in crate::Harness::Process::Supervisor) async fn Fn(
	Target:&[String],
) -> Result<Vec<(String, String)>, String> {

	let Deadline = Instant::now() + DrainTimeout::Const;

	let mut Accum:Vec<(String, Vec<Value>)> =
		Target.iter().map(|Target| (Target.clone(), Vec::new())).collect();

	let mut LastRaw:Vec<Option<String>> = vec![None; Target.len()];

	let mut LastNew = Instant::now();

	loop {
		let Pairs = Shock::Shock::MultiDrain::Fn(Target).await?;

		let mut Added = 0usize;

		for (Target, Text) in Pairs {
			let Some(Index) =
				Accum.iter().position(|(Known, _)| Known == &Target)

			else {
				continue;
			};

			match serde_json::from_str::<Value>(&Text) {
				Ok(Value::Array(Items)) => {
					Added += Items.len();

					Accum[Index].1.extend(Items);
				},

				_ => {
					if Accum[Index].1.is_empty() {
						LastRaw[Index] = Some(Text);
					}
				},
			}
		}

		if Added > 0 {
			LastNew = Instant::now();
		}

		if {
			let Eliminated:usize =
				Accum.iter().map(|(_, Items)| Items.len()).sum();

			Eliminated
		} > 0
			&& LastNew.elapsed() >= Quiet::Const
		{
			break;
		}

		if Instant::now() >= Deadline {
			break;
		}

		tokio::time::sleep(DrainPoll::Const).await;
	}

	let mut Out:Vec<(String, String)> = Vec::new();

	for (Index, (Target, Items)) in Accum.into_iter().enumerate() {
		Out.push((
			Target,

			if Items.is_empty() {
				LastRaw[Index].take().unwrap_or_else(|| {
					serde_json::to_string(&json!([])).unwrap()
				})
			} else {
				serde_json::to_string(&Items)
					.unwrap_or_else(|_| "[]".to_string())
			},
		));
	}

	Ok(Out)
}

use std::time::Instant;

use serde_json::{Value, json};

use super::{DrainPoll, DrainTimeout, Quiet};
