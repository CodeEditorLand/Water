//! # WaterPolicy::Match_Matcher: does a rule matcher accept a host method
//!
//! ## What this is
//!
//! Checks channel, method name, parameter type membership and return shape
//! (`optionalThenable`/`void`) against one host method signature.
//!
//! ## What it refuses
//!
//! - Nothing: pure predicate.

use crate::Model::{Host_Method, Matcher};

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
