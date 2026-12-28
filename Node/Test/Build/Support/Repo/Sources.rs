//! # Node::Test::Build::Support::Repo::Sources: Sources

//! ## Contract
//!
//! - Leaf `Support::Repo::Sources` of `Node::Test::Build`; the parent router
//!   contract applies.

/// The real unpatched `realm.js` and `pre_execution.js` from the Node
/// checkout, or the logged fallbacks when the checkout is absent or already
/// carries the surveyor patch (so the scratch apply test still starts from an
/// unpatched tree).
pub fn Fn() -> (String, String) {

	let Checkout = crate::Support::Files::Node::Fn();

	let Realm = Checkout.join("lib/internal/bootstrap/realm.js");

	let Execution = Checkout.join("lib/internal/process/pre_execution.js");

	if Checkout.join("configure").is_file()

		&& Realm.is_file()

		&& Execution.is_file()

	{
		let Realm_Text = std::fs::read_to_string(&Realm).expect("read realm");

		let Execution_Text =
			std::fs::read_to_string(&Execution).expect("read pre_execution");

		if !Realm_Text.contains("['surveyor', true, null]")

			&& !Execution_Text.contains("setupSurveyor")

		{
			return (Realm_Text, Execution_Text);
		}
	}

	(
		crate::Support::Repo::Fallback_Realm::Fn(),

		crate::Support::Repo::Fallback_Execution::Fn(),
	)
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
