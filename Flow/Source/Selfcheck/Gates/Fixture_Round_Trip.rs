//! # Flow::Selfcheck::Gates::Fixture_Round_Trip: Fixture_Round_Trip
//!
//! ## Contract
//!
//! - Leaf `Gates::Fixture_Round_Trip` of `Flow::Selfcheck`; the parent router
//!   contract applies.

pub(in crate::Selfcheck) fn Fn(WaterDir:&Path) -> Result<String, String> {

	let Model = Core::Input::Schema::Fn(WaterDir)?;

	let Temp = Scratch_Dir("round-trip");

	let Outcome = (|| {
		let Count = Schema::Fixture::Fn(&Model, &Temp)?;

		let Reparsed = Schema::Schema::Parse::Fn(
			&Temp.join("languageFeatures.ts"),

			&Temp.join("extHost.api.impl.ts"),
		)?;

		if Reparsed.Interfaces != Model.Interfaces
			|| Reparsed.Methods != Model.Methods
		{
			return Err("fixture round-trip changed schema interfaces or \
			            methods"
				.to_string());
		}

		Ok(format!("{Count} declaration(s) round-trip"))
	})();

	let _ = std::fs::remove_dir_all(&Temp);

	Outcome
}

use std::{
	path::{Path, PathBuf},
	sync::atomic::{AtomicUsize, Ordering},
};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use serde_json::{Value, json};

use crate::Selfcheck::{
	Counter::Const as Counter,
	Gates::{
		Fixture_Determinism::Fn as Fixture_Determinism,
		Naming::Fn as Naming,
	},
	Support::{
		Canonical::Fn as Canonical,
		Check::Fn as Check,
		Counts::Fn as Counts,
		Determinism::Fn as Determinism,
		Scratch_Dir::Fn as Scratch_Dir,
		Tail::Fn as Tail,
	},
	Tests::Fn as Tests,
};
