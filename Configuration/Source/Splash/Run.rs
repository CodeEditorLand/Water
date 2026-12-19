//! # Splash::Run: one full loop pass
//!
//! ## What this is
//!
//! One pass of the loop: fold events into profiles, diff declared surfaces
//! against observed ports, create a tile per observed port, promote mechanical
//! tiles to `Active` with a receipt, validate the layer chain on the first
//! tile, write tiles and receipts into the repository and report counts.
//!
//! ## What it refuses
//!
//! - A layer chain with a precedence collision: refused by `Layer::Chain`.
//! - A conflicting write: refused by `Repository::Write`.

/// Runs one Splash loop pass.
pub fn Fn(Fabric:&crate::Fabric::Struct, Repository:&crate::Repository::Struct, Events:&[crate::Event::Struct]) -> Result<crate::Report::Struct,String> {
	let Profiles = crate::Profile::Fold::Fn(Events);
	let Declared:Vec<String> = Fabric.Ports.iter().filter(|Item| Item.Role == crate::Role::Enum::Surface).map(|Item| Item.ID.clone()).collect();
	let Observed:Vec<String> = {
		let mut Seen:Vec<String> = Events.iter().map(|Item| Item.Port.clone()).collect();
		Seen.sort();
		Seen.dedup();
		Seen
	};
	let Gaps = crate::Splash::Diff::Fn(&Declared, &Observed, &[], &[]);
	let mut Tiles:Vec<crate::Tile::Struct> = Vec::new();
	let mut Receipts:Vec<crate::Receipt::Struct> = Vec::new();

	for Port in Observed.iter() {
		let mut Tile = crate::Tile::Struct::New("R3", Port);
		Tile = crate::Tile::Transition::Fn(&Tile, "Observe", "loop")?;

		let Rule = Gaps.iter().find(|Item| &Item.Port == Port).map(|Item| Item.Class.clone()).unwrap_or_else(|| "semantic".into());

		if Rule == "mechanical" {
			Tile.Provider = "Native".into();
			Tile.Handler = format!("handler:{}", Port);
			let (Next, Receipt) = crate::Splash::Promote::Fn(&Tile, &[format!("profile:{}", Port)], "ci", "mechanical")?;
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

	for Tile in Tiles.iter() {
		crate::Repository::Write::Fn(Repository, Tile)?;
	}

	for Row in Receipts.iter() {
		let File = crate::Repository::Path::Receipt(&Repository.Root, &Row.ID);

		if let Some(Parent) = File.parent() {
			std::fs::create_dir_all(Parent).map_err(|Error| Error.to_string())?;
		}

		std::fs::write(&File, format!("{}\n", Row.Digest)).map_err(|Error| Error.to_string())?;
	}

	let Active = Tiles.iter().filter(|Item| Item.State == crate::State::Enum::Active).count();
	let Digest = crate::Seal::Fn(&format!("{}|{}|{}|{}|{}", Tiles.len(), Active, Gaps.len(), Profiles.len(), Receipts.len()));

	Ok(crate::Report::Struct {
		Tiles:Tiles.len(),
		Active,
		Gap:Gaps.len(),
		Profiles:Profiles.len(),
		Events:Events.len(),
		Receipts:Receipts.len(),
		Layers:Layers.len(),
		Digest,
	})
}
