//! # Emit::Tables::Read::Read: Reads every optional table artifact before any file is written
//!
//! ## Contract
//!
//! - Leaf `Read::Read` of `Emit::Tables`; the parent router contract applies.

/// Reads every optional table artifact before any file is written.
pub fn Fn(WaterDir:&Path) -> Result<Tables, String> {
	let Policy = Policy_Rows(WaterDir)?;

	let Shortcuts = Shortcut_Rows(WaterDir)?;

	let UI = UI_Rows(WaterDir)?;

	Ok(Tables { Policy, Protocol:Protocol_Rows(WaterDir)?, Shortcuts, UI })
}

use std::path::Path;
use bbtree::unsync::BBTreeSet;
use serde_json::Value;
use Syntactic::TypeScript::Machine;

use crate::Tables::Read::Policy_Rows::Fn as Policy_Rows;
use crate::Tables::Row::Protocol::Struct as Protocol;
use crate::Tables::Read::Protocol_Rows::Fn as Protocol_Rows;
use crate::Tables::Read::Shortcut_Rows::Fn as Shortcut_Rows;
use crate::Tables::Tables::Struct as Tables;
use crate::Tables::Row::UI::Struct as UI;
use crate::Tables::Read::UI_Rows::Fn as UI_Rows;
