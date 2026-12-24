//! # Emit::Summary::Reverse_Artifacts: reverse-pass artifact list
//!
//! ## Contract
//!
//! - `Fn(WaterDir:&Path) -> Vec<String>`: derives the sorted reverse-pass
//!   artifact list relative to `WaterDir` from the reverse pass output: the
//!   `artifacts` array of `<WaterDir>/Reverse.json` when present, else the
//!   sorted `.rs` files under `<WaterDir>/Reverse/Mountain/Generated`. There is
//!   no literal artifact list here.
//!
//! ## Limits
//!
//! - Reports the reverse output already present; a directory with no reverse
//!   output reports an empty list.

/// Derives the sorted reverse-pass artifact list relative to `WaterDir`.
///
/// The reverse pass owns the artifact paths: `Reverse::Reverse::Fn::Fn` writes them
/// to `<WaterDir>/Reverse.json` under `artifacts` and materializes the stubs
/// under `<WaterDir>/Reverse/Mountain/Generated`. This reads that output rather
/// than keeping a second literal copy of the list.
pub fn Fn(WaterDir:&Path) -> Vec<String> {
	let Ledger = WaterDir.join("Reverse.json");

	if let Some(Text) = Hosted::File::ReadOptional::Fn(&Ledger) {
		if let Ok(Value) = Tabular::Record::JSON::Decode::Parse::Fn(&Text) {
			if let Some(Items) =
				Value.get("artifacts").and_then(serde_json::Value::as_array)
			{
				let mut Paths:Vec<String> = Items
					.iter()
					.filter_map(|Item| Item.as_str().map(String::from))
					.collect();

				Paths.sort();

				return Paths;
			}
		}
	}

	let Generated = WaterDir.join("Reverse").join("Mountain").join("Generated");

	if Generated.is_dir() {
		let mut Paths:Vec<String> =
			Hosted::Walk::Files::Fn(&Generated, Some("rs"))
				.into_iter()
				.filter_map(|Item| {
					Item.strip_prefix(WaterDir).ok().map(|Relative| {
						Relative.to_string_lossy().replace('\\', "/")
					})
				})
				.collect();

		Paths.sort();

		return Paths;
	}

	Vec::new()
}

use std::path::Path;
