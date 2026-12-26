//! # Coverage::Coverage::Port::Canonical_Port_By_Method: proxy method fallback
//!
//! ## Contract
//!
//! - `Fn(Port, Shape_Of) -> Option<String>`: fallback for proxy identifiers
//!   whose context key differs from their shape interface name (e.g.
//!   `MainThreadChatSkills` -> `MainThreadLanguageModelToolsShape`).
//!
//! ## Limits
//!
//! - Only matches when exactly one shape declares the method; shared with
//!   `Parity::Load_Events` for the same reason as `Canonical_Port`.

/// Fallback for proxy identifiers whose context key differs from their shape
/// interface name (e.g. `MainThreadChatSkills` ->
/// `MainThreadLanguageModelToolsShape`).
///
/// Shared with `Parity::Load_Events` for the same reason as `Canonical_Port`.
pub fn Fn(
	Port:&str,

	Shape_Of:&BBTreeMap<String, Vec<String>>,
) -> Option<String> {

	let Parts:Vec<&str> = Port.split('/').collect();

	if Parts.len() < 3 || Parts[0] != "ExtHostRPC" {
		return None;
	}

	let Shapes = Shape_Of.get(Parts[2])?;

	if Shapes.len() == 1 {
		return Some(format!("ExtHostRPC/{}", Shapes[0]));
	}

	None
}

use bbtree::unsync::BBTreeMap;
