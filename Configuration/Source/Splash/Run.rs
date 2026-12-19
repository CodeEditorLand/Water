//! # Splash::Run: one full loop pass
//!
//! ## What this is
//!
//! One pass of the loop: fold events into profiles, load promoter rules
//! (`promoter.json` or defaults), diff declared surfaces against observed
//! ports, create a tile per observed port, promote mechanical tiles to
//! `Active` with a receipt, clone tiles on re-entry (a port present in its own
//! call stack → `<base>@<depth>` with `Parent`/`Depth`/`Flow`), validate the
//! layer chain on the first tile, write tiles and receipts into the repository
//! and report counts.
//!
//! ## What it refuses
//!
//! - A layer chain with a precedence collision: refused by `Layer::Chain`.
//! - A conflicting write: refused by `Repository::Write`.
//! - A clone over `MaxDepth`: refused by `Tile::Clone` (`Depth_Exceeded`).

/// Runs one Splash loop pass.
pub fn Fn(
	Fabric:&crate::Fabric::Struct,

	Repository:&crate::Repository::Struct,

	Events:&[crate::Event::Struct],
) -> Result<crate::Report::Struct, String> {
	let Profile = crate::Profile::Fold::Fn(Events);

	let Rules = crate::Promoter::Load::Fn(&Repository.Root);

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

		crate::Layer::Chain::Fn(&Layer)?;
	}

	let Produced:Vec<crate::Tile::Struct> =
		WaferRow.iter().map(|Item| crate::Tile::From::Fn(Item)).collect();

	for Tile in Produced.iter() {
		crate::Repository::Write::Fn(Repository, Tile)?;
	}

	for Row in ReceiptRow.iter() {
		let File = crate::Repository::Path::Receipt(&Repository.Root, &Row.ID);

		if let Some(Parent) = File.parent() {
			std::fs::create_dir_all(Parent)
				.map_err(|Error| Error.to_string())?;
		}

		std::fs::write(&File, format!("{}\n", Row.Digest))
			.map_err(|Error| Error.to_string())?;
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
