//! # LibraryWater::Promoter::Load::Defaults: built-in promoter rules
//!
//! ## Contract
//!
//! - `Fn() -> Vec<crate::Promoter::Rule::Struct>`: returns `Base` plus
//!   `VSCodeAPI/window/show*` mechanical `discard-noop` nullack.
//!
//! ## Limits
//!
//! - A fixed literal extension of `Base::Fn`.

/// Returns the built-in promoter rules.
pub fn Fn() -> Vec<crate::Promoter::Rule::Struct> {

	let mut Rules = super::Base::Fn();

	Rules.push(crate::Promoter::Rule::Struct {
		Match:"VSCodeAPI/window/show*".into(),

		Class:"mechanical".into(),

		Template:"discard-noop".into(),

		Parity:"nullack".into(),
	});

	Rules
}
