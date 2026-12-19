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
		ID:Wafer.ID.clone(),

		Route:Wafer.Route.clone(),

		Surface:Wafer.Surface.clone(),

		Provider:Wafer.Provider.clone(),

		Handler:Wafer.Handler.clone(),

		To:Wafer.To.clone(),

		Via:Wafer.Via.clone(),

		State:Wafer.State,

		Parent:Wafer.Parent.clone(),

		Depth:Wafer.Depth,

		Flow:Wafer.Flow.clone(),

		Owner:Wafer.Owner.clone(),

		Evidence:Wafer.Evidence.clone(),

		Digest:crate::Wafer::Transition::Digest_Of(Wafer),
	}
}
