//! # Policy::Contract::Match::Matcher: does a rule matcher accept a host method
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
		if !Matcher
			.ParamTypes
			.iter()
			.any(|Type| Method.Param_Types.contains(Type))

		{
			return false;
		}
	}

	if let Some(Return) = &Matcher.Return {
		if !(match Return.as_str() {
			"optionalThenable" => Method.Return_Optional_Thenable,

			"void" => Method.Return_Void,

			_ => false,
		}) {
			return false;
		}
	}

	true
}

use Schema::Schema::Protocol::Shape::Host_Method::Struct as Host_Method;

use crate::Contract::Model::Classification::Matcher::Struct as Matcher;
