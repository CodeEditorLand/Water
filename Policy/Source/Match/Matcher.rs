//! # Policy::Match::Matcher: does a rule matcher accept a host method
//!
//! ## Contract
//!
//! - `Fn(<Matcher>, <Method>) -> bool`: checks channel, method name, parameter
//!   type membership and return shape (`optionalThenable`/`void`) against one
//!   host method signature.
//! - `MUST` treat an empty constraint as unconstrained; an unknown return-shape
//!   string matches nothing.
//!
//! ## Limits
//!
//! - Parameter types match by name membership, not position or count.
//! - Only the return shapes `optionalThenable` and `void` are recognized.

use Schema::Schema::Protocol::Host_Method;

use crate::Model::Matcher;

/// Returns whether one rule matcher accepts the host method.
pub fn Fn(Matcher:&Matcher, Method:&Host_Method) -> bool {

	if let Some(Channel) = &Matcher.Channel {
		if &Method.Channel != Channel {
			return false;
		}
	}

	if let Some(Name) = &Matcher.Method {
		if &Method.Method != Name {
			return false;
		}
	}

	if !Matcher.ParamTypes.is_empty() {
		let Hit = Matcher
			.ParamTypes
			.iter()
			.any(|Type| Method.Param_Types.contains(Type));

		if !Hit {
			return false;
		}
	}

	if let Some(Return) = &Matcher.Return {
		let Hit = match Return.as_str() {
			"optionalThenable" => Method.Return_Optional_Thenable,

			"void" => Method.Return_Void,

			_ => false,
		};

		if !Hit {
			return false;
		}
	}

	true
}
