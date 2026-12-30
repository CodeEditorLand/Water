//! # Wafer::Transition::Digest_Of: seal a Wafer row
//!
//! ## Contract
//!
//! - `Fn(Wafer:&Wafer::Struct) -> String`: seals `ID`, `Route`, `Surface`,
//!   `Provider`, `Handler`, `To`, `Via`, `State`, `Owner` and `Depth` through
//!   `Seal::Fn`.
//!
//! ## Limits
//!
//! - Covers the listed fields only; `Evidence`, `Parent` and `Flow` are not
//!   part of the seal.

/// Seals a Wafer row over its identity, routing, state, owner and depth.
pub fn Fn(Wafer:&crate::Wafer::Struct) -> String {

	crate::Seal::Fn(&format!(
		"{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",

		Wafer.ID,

		Wafer.Route,

		Wafer.Surface,

		Wafer.Provider,

		Wafer.Handler,

		Wafer.To,

		Wafer.Via,

		Wafer.State.Str(),

		Wafer.Owner,

		Wafer.Depth
	))
}
