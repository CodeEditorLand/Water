//! # Splash::Promote: move a tile to Active with a receipt
//!
//! ## What this is
//!
//! Takes an `Observed` or `Bound` tile to `Active` (`Bind` then `Activate`),
//! appends evidence, re-seals the digest and produces a `Receipt` row.
//!
//! ## What it refuses
//!
//! - A tile that cannot reach `Active` from its current state:
//!   `Promote_Refused`.

/// Promotes a tile to `Active`, returning the tile and its receipt.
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

	Next.Digest = crate::Wafer::Transition::Digest_Of(&Next);

	let mut Row = crate::Receipt::Struct {
		ID:format!("receipt:{}/{}", Next.ID, By),

		Tile:Next.ID.clone(),

		Event:"Promote".into(),

		By:By.into(),

		Why:Why.into(),

		Before:Before.Str().into(),

		After:Next.State.Str().into(),

		Evidence:Evidence.to_vec(),

		Digest:String::new(),
	};

	Row.Digest = crate::Seal::Fn(&format!(
		"{}|{}|{}|{}|{}|{}",
		Row.ID, Row.Tile, Row.Event, Row.Before, Row.After, Row.Why
	));

	Ok((Next, Row))
}
