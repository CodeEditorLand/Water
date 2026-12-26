//! # LibraryWater::Splash::Promote: move a tile to Active with a receipt
//!
//! ## Contract
//!
//! - `Fn(Tile:&crate::Wafer::Struct, Evidence:&[String], By:&str, Why:&str) ->
//!   Result<(crate::Wafer::Struct, crate::Receipt::Struct), String>`: clones
//!   the tile, applies `Bind` when `Observed` and `Activate` when `Bound`, then
//!   appends `Evidence`, re-seals `Digest`, and returns the `Active` tile with
//!   a `Promote` receipt carrying `Before`/`After` states, `By`, `Why`,
//!   `Evidence`, id `receipt:<tile id>/<By>` and a sha256 digest over
//!   `ID|Tile|Event|Before|After|Why`.
//! - Refuses a tile that cannot reach `Active` with `Promote_Refused`
//!   (mechanism: `Result`); transition refusals from `Wafer::Transition`
//!   propagate unchanged.
//!
//! ## Limits
//!
//! - Accepts an already-`Active` tile as a no-op promotion, producing a receipt
//!   whose `Before` and `After` are both `Active`.
//! - Receipt digest excludes `By` and `Evidence`; does not persist the tile or
//!   receipt and does not validate `By`.

/// Promotes a tile to `Active`, returning the tile and its receipt.
///
/// # Errors
///
/// Returns `Promote_Refused` when the resulting state is not `Active`, or a
/// `Wafer::Transition` refusal when `Bind`/`Activate` is illegal.
pub fn Fn(
	Tile:&crate::Wafer::Struct,

	Evidence:&[String],

	By:&str,

	Why:&str,
) -> Result<(crate::Wafer::Struct, crate::Receipt::Struct), String> {

	let Before = Tile.State;

	let mut Next = Tile.clone();

	if Next.State == crate::State::Enum::Observed {
		Next = crate::Wafer::Transition::Fn(&Next, "Bind", Why)?;
	}

	if Next.State == crate::State::Enum::Bound {
		Next = crate::Wafer::Transition::Fn(&Next, "Activate", Why)?;
	}

	if Next.State != crate::State::Enum::Active {
		return Err("Promote_Refused".into());
	}

	for Item in Evidence.iter() {
		Next.Evidence.push(Item.clone());
	}

	Next.Digest = crate::Wafer::Transition::Digest_Of::Fn(&Next);

	let mut Row = crate::Receipt::Struct {
		After:Next.State.Str().into(),

		Before:Before.Str().into(),

		By:By.into(),

		Digest:String::new(),

		Event:"Promote".into(),

		Evidence:Evidence.to_vec(),

		ID:format!("receipt:{}/{}", Next.ID, By),

		Tile:Next.ID.clone(),

		Why:Why.into(),
	};

	Row.Digest = crate::Seal::Fn(&format!(
		"{}|{}|{}|{}|{}|{}",

		Row.ID, Row.Tile, Row.Event, Row.Before, Row.After, Row.Why
	));

	Ok((Next, Row))
}
