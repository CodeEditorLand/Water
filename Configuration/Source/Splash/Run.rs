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
	let Profiles = crate::Profile::Fold::Fn(Events);

	let Rules = crate::Promoter::Load::Fn(&Repository.Root);

	let Declared:Vec<String> = Fabric
		.Ports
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

	let Gaps = crate::Splash::Diff::Fn(&Declared, &Observed, &[], &[]);

	let mut Tiles:Vec<crate::Wafer::Struct> = Vec::new();

	let mut Receipts:Vec<crate::Receipt::Struct> = Vec::new();

	let mut Clones = 0usize;

	for Event in Events.iter() {
		let Reentered = Event.Stack.iter().any(|Item| Item == &Event.Port);

		if Reentered {
			let Base = match Tiles
				.iter()
				.find(|Item| Item.Surface == Event.Port && Item.Depth == 0)
			{
				Some(Item) => Item.clone(),

				None => {
					let mut Tile = crate::Wafer::Struct::New("R3", &Event.Port);

					Tile =
						crate::Wafer::Transition::Fn(&Tile, "Observe", "loop")?;

					Tiles.push(Tile.clone());

					Tile
				},
			};

			let Depth =
				(Event.Stack.iter().filter(|Item| *Item == &Event.Port).count()
					as u16)
					.max(1);

			let Flow = if Event.Flow.is_empty() {
				"flow"
			} else {
				Event.Flow.as_str()
			};

			let Child = crate::Wafer::Clone::Fn(&Base, Depth, Flow, 8)?;

			Clones += 1;

			Tiles.push(Child);

			continue;
		}

		if Tiles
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

			Receipts.push(Receipt);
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

			Receipts.push(Receipt);
		}

		Tiles.push(Tile);
	}

	let mut Layers:Vec<crate::Layer::Struct> = Vec::new();

	if let Some(First) = Tiles.first() {
		Layers.push(crate::Layer::Struct {
			ID:format!("{}#5/Middleware", First.ID),
			Tile:First.ID.clone(),
			Kind:crate::LayerKind::Enum::Middleware,
			Handler:"trace".into(),
			Precedence:5,
			When:String::new(),
			State:"Active".into(),
			Why:"loop".into(),
			Digest:String::new(),
		});

		Layers.push(crate::Layer::Struct {
			ID:format!("{}#10/Guard", First.ID),
			Tile:First.ID.clone(),
			Kind:crate::LayerKind::Enum::Guard,
			Handler:"guard_rate_limit".into(),
			Precedence:10,
			When:"args.force != true".into(),
			State:"Active".into(),
			Why:"loop".into(),
			Digest:String::new(),
		});

		crate::Layer::Chain::Fn(&Layers)?;
	}

	let Produced:Vec<crate::Tile::Struct> =
		Tiles.iter().map(|Item| crate::Tile::From::Fn(Item)).collect();

	for Tile in Produced.iter() {
		crate::Repository::Write::Fn(Repository, Tile)?;
	}

	for Row in Receipts.iter() {
		let File = crate::Repository::Path::Receipt(&Repository.Root, &Row.ID);

		if let Some(Parent) = File.parent() {
			std::fs::create_dir_all(Parent)
				.map_err(|Error| Error.to_string())?;
		}

		std::fs::write(&File, format!("{}\n", Row.Digest))
			.map_err(|Error| Error.to_string())?;
	}

	let Active = Tiles
		.iter()
		.filter(|Item| Item.State == crate::State::Enum::Active)
		.count();

	let Digest = crate::Seal::Fn(&format!(
		"{}|{}|{}|{}|{}|{}",
		Tiles.len(),
		Active,
		Clones,
		Gaps.len(),
		Profiles.len(),
		Receipts.len()
	));

	Ok(crate::Report::Struct {
		Tiles:Tiles.len(),
		Active,
		Clones,
		Gap:Gaps.len(),
		Profiles:Profiles.len(),
		Events:Events.len(),
		Receipts:Receipts.len(),
		Layers:Layers.len(),
		Produced,
		Digest,
	})
}
