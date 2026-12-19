//! # WaterPolicy::Match_Rules: match the ordered rule table to a host method
//!
//! ## What this is
//!
//! First matching rule wins; an unmatched host method defaults to
//! `Read`/`Fuzz` with a reason naming the host channel and method.
//!
//! ## What it refuses
//!
//! - Nothing: pure lookup with a default.

use crate::Model::{Effect, Host_Method, Rule, Strategy};

pub fn Fn(Rules:&[Rule], Method:&Host_Method) -> (Effect, Strategy, String) {
	for Rule in Rules {
		if Rule
			.Any
			.iter()
			.any(|Matcher| crate::Match_Matcher::Fn(Matcher, Method))
		{
			return (Rule.Effect, Rule.Strategy, Rule.Reason.clone());
		}
	}

	(
		Effect::Read,
		Strategy::Fuzz,
		format!(
			"reaches host channel {}.{} with no matching rule",
			Method.Channel, Method.Method
		),
	)
}
