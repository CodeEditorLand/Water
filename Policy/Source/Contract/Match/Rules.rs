//! # Policy::Contract::Match::Rules: match the ordered rule table to a host method
//!
//! ## Contract
//!
//! - `Fn(<Rules>, <Method>) -> (Effect, Strategy, String)`: returns the first
//!   rule whose `Any` matcher accepts `Method`, else `Read`/`Fuzz` with a
//!   reason naming the host channel and method.
//!
//! ## Limits
//!
//! - Rule order is significant; later matching rules are never consulted.
//! - An unmatched host method is never an error.

/// Returns the first matching rule's effect, strategy and reason, or the
/// default.
pub fn Fn(Rules:&[Rule], Method:&Host_Method) -> (Effect, Strategy, String) {

	for Rule in Rules {
		if Rule
			.Any
			.iter()
			.any(|Matcher| crate::Match::Matcher::Fn(Matcher, Method))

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

use Schema::Schema::Protocol::Shape::Host_Method::Struct as Host_Method;

use crate::Contract::Model::Classification::{
	Effect::Enum as Effect,
	Rule::Struct as Rule,
	Strategy::Enum as Strategy,
};
