//! # Emit::Cocoon::Protocol::Resolve_Shape: Resolves one observed `MainThread` port name to a declared shape
//!
//! ## Contract
//!
//! - Leaf `Protocol::Resolve_Shape` of `Emit::Cocoon`; the parent router
//!   contract applies.

/// Resolves one observed `MainThread` port name to a declared shape.
pub(crate) fn Fn(Name:&str, Known:&BBTreeSet<String>) -> Option<String> {

	if Name == "MainThreadChatSkills"
		&& Known.contains("MainThreadLanguageModelToolsShape")

	{
		return Some("MainThreadLanguageModelToolsShape".to_string());
	}

	if Known.contains(Name) {
		return Some(Name.to_string());
	}

	let Shape = format!("{}Shape", Name);

	if Known.contains(&Shape) {
		return Some(Shape);
	}

	if let Some(Position) = Name.find(|Item:char| Item.is_ascii_digit()) {
		let (Base, Digits) = Name.split_at(Position);

		let Candidate = format!("{}Shape{}", Base, Digits);

		if Known.contains(&Candidate) {
			return Some(Candidate);
		}
	}

	None
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;
