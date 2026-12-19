//! # Tile::From: Wafer to Tile
//!
//! ## What this is
//!
//! Copies the durable fields of a development `Wafer` into a preserved
//! `Tile` and re-seals the digest.
//!
//! ## What it refuses
//!
//! - Nothing: the conversion is total.

/// Converts a Wafer into the preserved Tile row.
pub fn Fn(Wafer:&crate::Wafer::Struct) -> crate::Tile::Struct {
	crate::Tile::Struct {
		Depth:Wafer.Depth,

		Digest:crate::Wafer::Transition::Digest_Of(Wafer),

		Evidence:Wafer.Evidence.clone(),

		Flow:Wafer.Flow.clone(),

		Handler:Wafer.Handler.clone(),

		ID:Wafer.ID.clone(),

		Owner:Wafer.Owner.clone(),

		Parent:Wafer.Parent.clone(),

		Provider:Wafer.Provider.clone(),

		Route:Wafer.Route.clone(),

		State:Wafer.State,

		Surface:Wafer.Surface.clone(),

		To:Wafer.To.clone(),

		Via:Wafer.Via.clone(),
	}
}
