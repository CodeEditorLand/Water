//! # Flow::Promotion::Recompute: recompute states and counts
//!
//! ## Contract
//!
//! - `Fn(Ledger:&mut Value) -> Result<(usize, usize), String>`: recomputes the
//!   `states` map and the state/corroboration counts from the ledger rows;
//!   returns `(ProductTile count, total)`.
//!
//! ## Limits
//!
//! - Reads and rewrites the existing ledger only; it does not promote rows.

/// Recomputes the `states` map and the state/corroboration counts from the
/// ledger rows.
pub(super) fn Fn(Ledger:&mut Value) -> Result<(usize, usize), String> {

	let Rows = Ledger
		.get("surfaces")
		.and_then(|Item| Item.as_array())
		.ok_or_else(|| "Promotion refused: Surfaces_Missing".to_string())?
		.clone();

	let mut Lists:BBTreeMap<String, Vec<String>> = BBTreeMap::new();

	for State in super::States::Fn() {
		Lists.insert(
			RouteState::Switch::State_Name::Fn(State).to_string(),

			Vec::new(),
		);
	}

	let mut Corroboration_Rows:usize = 0;

	let mut Corroboration_Disagreements:usize = 0;

	let mut Corroboration_Disagreement_Gaps:usize = 0;

	let mut Corroboration_Not_Independent:usize = 0;

	for Row in Rows.iter() {
		let Surface = Row
			.get("Surface")
			.and_then(|Item| Item.as_str())
			.filter(|Item| !Item.trim().is_empty())
			.ok_or_else(|| "Promotion refused: Surface_Missing".to_string())?;

		let State_Text =
			Row.get("State").and_then(|Item| Item.as_str()).ok_or_else(
				|| format!("Promotion refused: State_Missing: {Surface}"),
			)?;

		Lists
			.entry(
				RouteState::Switch::State_Name::Fn(
					RouteState::Switch::State_Parse::Fn(State_Text)
						.ok_or_else(|| {
							format!(
								"Promotion refused: Unknown_State: {Surface} = {State_Text}"
							)
						})?,
				)
				.to_string(),
			)
			.or_default()
			.push(Surface.to_string());

		if let Some(Evidence) =
			Row.get("Corroboration").filter(|Item| Item.is_object())

		{
			Corroboration_Rows += 1;

			let Agree = Evidence
				.get("Agree")
				.and_then(|Item| Item.as_bool())
				.unwrap_or(false);

			if !Agree {
				Corroboration_Disagreements += 1;
			}

			if Agree
				&& !Evidence
					.get("Independent")
					.and_then(|Item| Item.as_bool())
					.unwrap_or(false)

			{
				Corroboration_Not_Independent += 1;
			}
		}

		if Row
			.get("Classification")
			.and_then(|Item| Item.as_str())
			.is_some_and(|Item| Item == "Disagreement")

		{
			Corroboration_Disagreement_Gaps += 1;
		}
	}

	let Count =
		|Name:&str| -> usize { Lists.get(Name).map(Vec::len).unwrap_or(0) };

	let mut States_Value = serde_json::Map::new();

	for State in super::States::Fn() {
		let Name = RouteState::Switch::State_Name::Fn(State).to_string();

		States_Value.insert(
			Name.clone(),

			json!(Lists.get(&Name).cloned().unwrap_or_default()),
		);
	}

	Ledger["states"] = Value::Object(States_Value);

	let mut Counts = Ledger
		.get("counts")
		.cloned()
		.filter(|Item| Item.is_object())
		.unwrap_or_else(|| json!({}));

	if let Some(Object) = Counts.as_object_mut() {
		for State in super::States::Fn() {
			let Name = RouteState::Switch::State_Name::Fn(State).to_string();

			Object.insert(Name.clone(), json!(Count(&Name)));
		}

		Object.insert("total".into(), json!(Rows.len()));

		Object.insert(
			"corroborationCorroborated".into(),

			json!(Count("Corroborated")),
		);

		Object.insert(
			"corroborationDisagreements".into(),

			json!(Corroboration_Disagreements),
		);

		Object.insert(
			"corroborationDisagreementGaps".into(),

			json!(Corroboration_Disagreement_Gaps),
		);

		Object.insert(
			"corroborationNotIndependent".into(),

			json!(Corroboration_Not_Independent),
		);

		Object.insert("corroborationRows".into(), json!(Corroboration_Rows));
	}

	Ledger["counts"] = Counts;

	Ok((Count("ProductTile"), Rows.len()))
}

use bbtree::unsync::BBTreeMap;

use serde_json::{Value, json};

use crate::RouteState;
