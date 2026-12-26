//! # Policy::Source::Digest::Inputs: digest over pinned inputs
//!
//! ## Contract
//!
//! - `Fn(<Inputs>) -> String`: sha256 over one `path:digest` line per given
//!   input.
//! - `MUST` emit lowercase hex only.
//!
//! ## Limits
//!
//! - `Inputs` neither sorts nor deduplicates its argument; callers pass the
//!   pinned list sorted.

/// Digest over the given pinned inputs: one `path:digest` line each.
pub fn Fn(Inputs:&[Input_Digest]) -> String {

	let mut Body = String::new();

	for Input in Inputs {
		Body.push_str(&Input.Path);

		Body.push(':');

		Body.push_str(&Input.Digest);

		Body.push('\n');
	}

	super::Text::Fn(&Body)
}

use crate::Contract::Model::Structure::Input_Digest::Struct as Input_Digest;
