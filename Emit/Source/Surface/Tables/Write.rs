//! # Emit::Tables::Write: Writes every present typed table and records its filename
//!
//! ## Contract
//!
//! - Leaf `Write` of `Emit::Tables`; the parent router contract applies.

use std::path::Path;
use bbtree::unsync::BBTreeSet;
use serde_json::Value;
use Syntactic::TypeScript::Machine;

use crate::Tables::Source::Policy_Source::Fn as Policy_Source;
use crate::Tables::Row::Protocol::Struct as Protocol;
use crate::Tables::Source::Protocol_Source::Fn as Protocol_Source;
use crate::Tables::Source::Shortcuts_Source::Fn as Shortcuts_Source;
use crate::Tables::Tables::Struct as Tables;
use crate::Tables::Row::UI::Struct as UI;
use crate::Tables::Source::UI_Source::Fn as UI_Source;

/// Writes every present typed table and records its filename.
pub fn Fn(
	Generated:&Path,

	Tables:&Tables,

	Emitted:&mut BBTreeSet<String>,
) -> Result<usize, String> {
	let mut Outputs:Vec<(&str, String)> = Vec::new();

	if let Some(Rows) = &Tables.Policy {
		Outputs.push(("Policy.ts", Policy_Source(Rows)?));
	}

	if let Some(Protocol) = &Tables.Protocol {
		Outputs.push(("Protocol.ts", Protocol_Source(Protocol)?));
	}

	if let Some(Rows) = &Tables.Shortcuts {
		Outputs.push(("Shortcuts.ts", Shortcuts_Source(Rows)?));
	}

	if let Some(UI) = &Tables.UI {
		Outputs.push(("UI.ts", UI_Source(UI)?));
	}

	let mut Count = 0usize;

	for (Name, Text) in &Outputs {
		crate::Write::Fn(&Generated.join(*Name), Text)?;

		Emitted.insert((*Name).to_string());

		Count += 1;
	}

	Ok(Count)
}
