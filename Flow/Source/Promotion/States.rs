//! # Flow::Promotion::States: six switch states in ledger order
//!
//! ## Contract
//!
//! - `Fn() -> [State; 6]`: returns the six switch states in ledger order.
//!
//! ## Limits
//!
//! - Fixed order; it does not read the ledger.

/// Returns the six switch states in ledger order.
pub(super) fn Fn() -> [State; 6] {

	[
		State::DriverCandidate,

		State::Observed,

		State::Classified,

		State::Corroborated,

		State::ProductTile,

		State::Gap,
	]
}

use crate::RouteState::State::Enum as State;
