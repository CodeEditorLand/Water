//! # Coverage::Coverage::Port::Canonical_Port: canonical runtime port identity
//!
//! ## Contract
//!
//! - `Fn(Port, Shape_Of, Proxy_Order) -> Option<String>`: maps runtime ports to
//!   their canonical declared identity: `ExtHostRPC/<numeric id>/$method` ->
//!   `ExtHostRPC/<Shape>`, `ExtHostRPC/MainThread<X>/$method` ->
//!   `ExtHostRPC/MainThread<X>Shape`, `Node/<builtin>/<method>` ->
//!   `Node/<builtin>`.
//!
//! ## Limits
//!
//! - Shared with `Parity::Load_Events` so observed gRPC calls normalize to the
//!   same surfaces here and in the replay ledger.

/// Maps runtime ports to their canonical declared identity:
/// `ExtHostRPC/<numeric id>/$method` -> `ExtHostRPC/<Shape>`,
/// `ExtHostRPC/MainThread<X>/$method` -> `ExtHostRPC/MainThread<X>Shape`,
/// `Node/<builtin>/<method>` -> `Node/<builtin>`.
///
/// Shared with `Parity::Load_Events` so observed gRPC calls normalize to the
/// same surfaces here and in the replay ledger.
pub fn Fn(
	Port:&str,

	Shape_Of:&BBTreeMap<String, Vec<String>>,

	Proxy_Order:&[String],
) -> Option<String> {

	let Parts:Vec<&str> = Port.split('/').collect();

	if Parts.len() >= 3 && Parts[0] == "ExtHostRPC" {
		let Segment = Parts[1];

		let Method = Parts[2];

		if Segment.starts_with("MainThread") {
			let Shape = if let Some(Stem) = Segment.strip_suffix('2') {
				format!("{Stem}Shape2")
			} else if Segment.ends_with("Shape") {
				Segment.to_string()
			} else {
				format!("{Segment}Shape")
			};

			return Some(format!("ExtHostRPC/{Shape}"));
		}

		if let Ok(Index) = Segment.parse::<usize>() {
			if Index >= 1 && Index <= Proxy_Order.len() {
				return Some(format!("ExtHostRPC/{}", Proxy_Order[Index - 1]));
			}
		}

		if Segment.ends_with("Shape") {
			return Some(format!("ExtHostRPC/{}", Segment));
		}

		if let Some(Shapes) = Shape_Of.get(Method) {
			if Shapes.len() == 1 {
				return Some(format!("ExtHostRPC/{}", Shapes[0]));
			}
		}
	}

	if Parts.len() >= 3 && Parts[0] == "Node" {
		return Some(format!("Node/{}", Parts[1]));
	}

	None
}

use bbtree::unsync::BBTreeMap;
