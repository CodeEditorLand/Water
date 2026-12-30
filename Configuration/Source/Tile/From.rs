//! # Tile::From: Wafer to Tile
//!
//! ## Contract
//!
//! - `Fn(Wafer:&Wafer::Struct) -> Tile::Struct`: copies the durable fields of
//!   `Wafer` into a `Tile::Struct` and sets `Digest` to
//!   `Wafer::Transition::Digest_Of::Fn(Wafer)`.
//! - `MUST` keep `ID`, `Route`, `Surface`, `Provider`, `Handler`, `To`, `Via`,
//!   `State`, `Parent`, `Depth`, `Flow`, `Owner` and `Evidence` equal to the
//!   source `Wafer`.
//!
//! ## Limits
//!
//! - Does not validate or transition the row; the conversion is total.

/// Converts a Wafer into the preserved Tile row, sealing `Digest` from the
/// source Wafer.
pub fn Fn(Wafer:&crate::Wafer::Struct) -> crate::Tile::Struct {

	crate::Tile::Struct {
		Depth:Wafer.Depth,

		Digest:crate::Wafer::Transition::Digest_Of::Fn(Wafer),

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
