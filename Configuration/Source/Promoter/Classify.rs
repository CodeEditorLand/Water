//! # LibraryWater::Promoter::Classify: match a port against the rules
//!
//! ## Contract
//!
//! - `Fn(Rules:&[crate::Promoter::Rule::Struct], Port:&str) ->
//!   crate::Promoter::Rule::Struct`: scans `Rules` in order and returns a clone
//!   of the first match; a pattern ending in `*` matches by `starts_with` on
//!   the prefix before `*`, any other pattern matches by exact equality.
//! - Refuses nothing: classification is total; no match returns `{ Match: "*",
//!   Class: "semantic", Template: "", Parity: "" }` (mechanism: fallback
//!   struct).
//!
//! ## Limits
//!
//! - Supports only a trailing `*` prefix wildcard, not globs, regex or
//!   escaping; the bare pattern `*` matches every port because its prefix is
//!   empty.
//! - Rule order decides ties: later matching rules are never consulted.

/// Classifies `Port` against `Rules`.
pub fn Fn(
	Rules:&[crate::Promoter::Rule::Struct],

	Port:&str,
) -> crate::Promoter::Rule::Struct {

	for Rule in Rules.iter() {
		if if let Some(Prefix) = Rule.Match.strip_suffix('*') {
			Port.starts_with(Prefix)
		} else {
			Port == Rule.Match
		} {
			return Rule.clone();
		}
	}

	crate::Promoter::Rule::Struct {
		Class:"semantic".into(),

		Match:"*".into(),

		Parity:String::new(),

		Template:String::new(),
	}
}
