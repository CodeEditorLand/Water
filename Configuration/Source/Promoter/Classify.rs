//! # Promoter::Classify: match a port against the rules
//!
//! ## What this is
//!
//! First matching rule wins: a pattern ending in `*` is a prefix match, any
//! other pattern is an exact match. No match → `semantic` (queued, not
//! guessed).
//!
//! ## What it refuses
//!
//! - Nothing: classification is total; unmatched ports are `semantic`.

/// Classifies `Port` against `Rules`.
pub fn Fn(
	Rules:&[crate::Promoter::Rule::Struct],

	Port:&str,
) -> crate::Promoter::Rule::Struct {
	for Rule in Rules.iter() {
		let Matched = if let Some(Prefix) = Rule.Match.strip_suffix('*') {
			Port.starts_with(Prefix)
		} else {
			Port == Rule.Match
		};

		if Matched {
			return Rule.clone();
		}
	}

	crate::Promoter::Rule::Struct {
		Match:"*".into(),

		Class:"semantic".into(),

		Template:String::new(),

		Parity:String::new(),
	}
}
