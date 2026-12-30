//! # LibraryWater::Splash::Run: one full loop pass
//!
//! ## Contract
//!
//! - `Fn(Fabric:&crate::Fabric::Struct,
//!   Repository:&crate::Repository::Handle::Struct,
//!   Events:&[crate::Event::Struct]) -> Result<crate::Report::Struct, String>`:
//!   folds events into profiles, loads promoter rules, diffs declared `Surface`
//!   ports against observed event ports, and walks events: a re-entry (port
//!   present in its own `Stack`) creates a `Wafer::Clone` child at the stack
//!   count with max depth 8; otherwise a new `R3` wafer is observed and
//!   promoted to `Active` with a receipt when its rule class is `mechanical` or
//!   `passthrough`. When at least one wafer exists, adds a fixed `Middleware`
//!   layer at precedence 5 and `Guard` layer at precedence 10 to the first
//!   wafer and validates the chain, converts wafers to `Tile` rows, writes each
//!   tile through `Repository::Write`, writes each receipt digest to
//!   `Repository::Path::Receipt::Fn`, and returns the `Report` counts with a
//!   sha256 digest over `Tile|Active|Clone|Gap|Profile|Receipt`.
//! - Refuses a layer precedence collision via `Layer::Chain::Fn::Fn`
//!   (`Precedence_Collision`), a conflicting tile write via
//!   `Repository::Write::Fn` (`Digest_Conflict`), a clone depth over 8 via
//!   `Wafer::Clone::Fn` (`Depth_Exceeded`), and transition refusals from
//!   `Wafer::Transition::Fn` (mechanism: `Result`/`?`).
//!
//! ## Limits
//!
//! - Writes receipt files containing only the receipt digest, not receipt JSON,
//!   and never writes the redb `Receipt` table.
//! - Only `mechanical` and `passthrough` classes are promoted; other classes
//!   stay `Observed`.
//! - The layer chain is fixed to the two hardcoded layers on the first wafer;
//!   gaps pass empty `Tested` and `Implemented` lists.
//! - Partial failure does not roll back tiles or receipts already written.

/// Runs one Splash loop pass.
///
/// # Errors
///
/// Returns `Precedence_Collision`, `Digest_Conflict`, `Depth_Exceeded`, a
/// transition refusal, or an underlying database/file error string.
pub fn Fn(
	Fabric:&crate::Fabric::Struct,

	Repository:&crate::Repository::Handle::Struct,

	Events:&[crate::Event::Struct],
) -> Result<crate::Report::Struct, String> {

	let Profile = crate::Profile::Fold::Fn(Events);

	let Rules = crate::Promoter::Load::Fn::Fn(&Repository.Root);

	let Declared:Vec<String> = Fabric
		.Port
		.iter()
		.filter(|Item| Item.Role == crate::Role::Enum::Surface)
		.map(|Item| Item.ID.clone())
		.collect();

	let Observed:Vec<String> = {
		let mut Seen:Vec<String> =
			Events.iter().map(|Item| Item.Port.clone()).collect();

		Seen.sort();

		Seen.dedup();

		Seen
	};

	let Gap = crate::Splash::Diff::Fn(&Declared, &Observed, &[], &[]);

	let mut WaferRow:Vec<crate::Wafer::Struct> = Vec::new();

	let mut ReceiptRow:Vec<crate::Receipt::Struct> = Vec::new();

	let mut Clone = 0usize;

	for Event in Events.iter() {
		if Event.Stack.iter().any(|Item| Item == &Event.Port) {
			let Child = crate::Wafer::Clone::Fn(
				&(match WaferRow
					.iter()
					.find(|Item| Item.Surface == Event.Port && Item.Depth == 0)
				{
					Some(Item) => Item.clone(),

					None => {
						let mut Tile =
							crate::Wafer::Struct::New("R3", &Event.Port);

						Tile = crate::Wafer::Transition::Fn(
							&Tile, "Observe", "loop",
						)?;

						WaferRow.push(Tile.clone());

						Tile
					},
				}),

				(Event.Stack.iter().filter(|Item| *Item == &Event.Port).count()
					as u16)
					.max(1),

				if Event.Flow.is_empty() {
					"flow"
				} else {
					Event.Flow.as_str()
				},

				8,
			)?;

			Clone += 1;

			WaferRow.push(Child);

			continue;
		}

		if WaferRow
			.iter()
			.any(|Item| Item.Surface == Event.Port && Item.Depth == 0)

		{
			continue;
		}

		let mut Tile = crate::Wafer::Struct::New("R3", &Event.Port);

		Tile = crate::Wafer::Transition::Fn(&Tile, "Observe", "loop")?;

		let Rule = crate::Promoter::Classify::Fn(&Rules, &Event.Port);

		if Rule.Class == "mechanical" {
			Tile.Provider = "Native".into();

			Tile.Handler = format!("handler:{}", Event.Port);

			let (Next, Receipt) = crate::Splash::Promote::Fn(
				&Tile,

				&[format!("profile:{}", Event.Port)],

				"ci",

				"mechanical",
			)?;

			Tile = Next;

			ReceiptRow.push(Receipt);
		} else if Rule.Class == "passthrough" {
			Tile.Provider = "Passthrough".into();

			Tile.Handler = format!("passthrough:{}", Event.Port);

			let (Next, Receipt) = crate::Splash::Promote::Fn(
				&Tile,

				&[format!("profile:{}", Event.Port)],

				"ci",

				"passthrough",
			)?;

			Tile = Next;

			ReceiptRow.push(Receipt);
		}

		WaferRow.push(Tile);
	}

	let mut Layer:Vec<crate::Layer::Struct> = Vec::new();

	if let Some(First) = WaferRow.first() {
		Layer.push(crate::Layer::Struct {
			Digest:String::new(),
			Handler:"trace".into(),
			ID:format!("{}#5/Middleware", First.ID),
			Kind:crate::LayerKind::Enum::Middleware,
			Precedence:5,
			State:"Active".into(),
			Tile:First.ID.clone(),
			When:String::new(),
			Why:"loop".into(),
		});

		Layer.push(crate::Layer::Struct {
			Digest:String::new(),
			Handler:"guard_rate_limit".into(),
			ID:format!("{}#10/Guard", First.ID),
			Kind:crate::LayerKind::Enum::Guard,
			Precedence:10,
			State:"Active".into(),
			Tile:First.ID.clone(),
			When:"args.force != true".into(),
			Why:"loop".into(),
		});

		crate::Layer::Chain::Fn::Fn(&Layer)?;
	}

	let Produced:Vec<crate::Tile::Struct> =
		WaferRow.iter().map(|Item| crate::Tile::From::Fn(Item)).collect();

	for Tile in Produced.iter() {
		crate::Repository::Write::Fn(Repository, Tile)?;
	}

	for Row in ReceiptRow.iter() {
		Hosted::File::Write::Fn(
			&crate::Repository::Path::Receipt::Fn(&Repository.Root, &Row.ID),

			&format!("{}\n", Row.Digest),
		)?;
	}

	let Active = WaferRow
		.iter()
		.filter(|Item| Item.State == crate::State::Enum::Active)
		.count();

	let Digest = crate::Seal::Fn(&format!(
		"{}|{}|{}|{}|{}|{}",

		WaferRow.len(),

		Active,

		Clone,

		Gap.len(),

		Profile.len(),

		ReceiptRow.len()
	));

	Ok(crate::Report::Struct {
		Active,
		Clone,
		Digest,
		Events:Events.len(),
		Gap:Gap.len(),
		Layer:Layer.len(),
		Produced,
		Profile:Profile.len(),
		Receipt:ReceiptRow.len(),
		Tile:WaferRow.len(),
	})
}
