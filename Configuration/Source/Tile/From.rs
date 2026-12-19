//! # Tile::From: Chip to Tile
//!
//! ## What this is
//!
//! Copies the durable fields of a development `Chip` into a preserved
//! `Tile` and re-seals the digest.
//!
//! ## What it refuses
//!
//! - Nothing: the conversion is total.

/// Converts a Chip into the preserved Tile row.
pub fn Fn(Chip:&crate::Chip::Struct) -> crate::Tile::Struct {
	crate::Tile::Struct {
		ID:Chip.ID.clone(),
		Route:Chip.Route.clone(),
		Surface:Chip.Surface.clone(),
		Provider:Chip.Provider.clone(),
		Handler:Chip.Handler.clone(),
		To:Chip.To.clone(),
		Via:Chip.Via.clone(),
		State:Chip.State,
		Parent:Chip.Parent.clone(),
		Depth:Chip.Depth,
		Flow:Chip.Flow.clone(),
		Owner:Chip.Owner.clone(),
		Evidence:Chip.Evidence.clone(),
		Digest:crate::Chip::Transition::Digest_Of(Chip),
	}
}
