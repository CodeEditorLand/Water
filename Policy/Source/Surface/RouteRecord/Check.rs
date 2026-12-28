//! # Policy::Surface::RouteRecord::Check: route spec consistency gate
//!
//! ## Contract
//!
//! - `Fn() -> Result<(), String>`: validates the authored route spec tables
//!   before a route document is generated. Every profile and every
//!   route-relevant overlay MUST map to a known preset; every named route
//!   `R<n>` MUST have a unique contiguous id, an allowed status, a non-empty
//!   reason and evidence; a named route marked `Valid` MUST pass
//!   `Combination::Validate_Combination` and a named route marked `Invalid`
//!   MUST be refused by it. Reports every violation in one `RouteRecord check
//!   refused: ...` error; no early exit.
//! - `MUST` accept `Gate` rows regardless of the core validator, because named
//!   `Gate` rows may carry finer dimension values (`Embedded`, `RemoteWeb`,
//!   `CocoonInProcess`) that the core grid does not enumerate.
//!
//! ## Limits
//!
//! - Reads the explicit spec tables only; it does not re-read Mountain's
//!   `Route.rs` or the notes at runtime.

/// Validates the authored route spec tables before a route document is
/// generated.
pub fn Fn() -> Result<(), String> {

	let mut Violations:Vec<String> = Vec::new();

	for (Name, Preset_Name) in PROFILES {
		if Preset(Preset_Name).is_none() {
			Violations.push(format!(
				"profile `{Name}` maps to unknown preset `{Preset_Name}`"
			));
		}
	}

	for (Name, Implied) in OVERLAYS {
		if let Some(Preset_Name) = Implied {
			if Preset(Preset_Name).is_none() {
				Violations.push(format!(
					"overlay `{Name}` maps to unknown preset `{Preset_Name}`"
				));
			}
		}
	}

	let mut Seen:BBTreeSet<String> = BBTreeSet::new();

	let mut Numbers:Vec<usize> = Vec::new();

	for Row in Rows().into_iter().filter(|Row| Row.Kind == "Route") {
		if !Seen.insert(Row.ID.clone()) {
			Violations
				.push(format!("named route `{}` is declared twice", Row.ID));
		}

		if let Some(Number) =
			Row.ID.strip_prefix('R').and_then(|Each| Each.parse::<usize>().ok())

		{
			Numbers.push(Number);
		} else {
			Violations.push(format!(
				"named route `{}` is not an R<number> id",

				Row.ID
			));
		}

		if !matches!(Row.Status.as_str(), "Valid" | "Invalid" | "Gate") {
			Violations.push(format!(
				"named route `{}` has unknown status `{}`",

				Row.ID, Row.Status
			));
		}

		if Row.Reason.trim().is_empty() {
			Violations.push(format!("named route `{}` has no reason", Row.ID));
		}

		if Row.Evidence.trim().is_empty() {
			Violations
				.push(format!("named route `{}` has no evidence", Row.ID));
		}

		let Combination = Validate_Combination(
			&Row.Shell,

			&Row.Workbench,

			&Row.ExtensionHost,

			&Row.Transport,
		);

		match Row.Status.as_str() {
			"Valid" => {
				if let Err(Error) = Combination {
					Violations.push(format!(
						"named route `{}` is marked Valid but the combination \
						 validator refuses it: {Error}",
						Row.ID
					));
				}
			},

			"Invalid" => {
				if Combination.is_ok() {
					Violations.push(format!(
						"named route `{}` is marked Invalid but passes the \
						 combination invariants",
						Row.ID
					));
				}
			},

			_ => {},
		}
	}

	Numbers.sort_unstable();

	if Numbers != {
		let Eliminated:Vec<usize> = (1..=Numbers.len()).collect();

		Eliminated
	} {
		Violations.push(format!(
			"named route ids are not the contiguous sequence R1..R{}",

			Numbers.len()
		));
	}

	if Violations.is_empty() {
		Ok(())
	} else {
		Err(format!("RouteRecord check refused: {}", Violations.join("; ")))
	}
}

use bbtree::unsync::BBTreeSet;

use crate::Surface::RouteRecord::{
	Combination::{
		Preset::Fn as Preset,
		Validate_Combination::Fn as Validate_Combination,
	},
	Constants::{Overlays::Const as OVERLAYS, Profiles::Const as PROFILES},
	Rows::Fn as Rows,
};
