//! # CLI::Run::Emit_Check: compare emitted trees with committed trees
//!
//! ## Contract
//!
//! - `Fn(Mountain:&Path, WaterDir:&Path) -> Result<(), String>`: emits into a
//!   temporary Mountain tree and compares the declared
//!   `Configuration/Generated/Water` tree (and the
//!   `Configuration/Override/Water` tree when a Water overlay exists) with the
//!   committed one (R22 gate): every emitted file must match the tree.
//!
//! ## Limits
//!
//! - Compares only trees the repository actually carries: an absent committed
//!   tree is not a difference.

pub(super) fn Fn(Mountain:&Path, WaterDir:&Path) -> Result<(), String> {

	let Temp = std::env::temp_dir()
		.join(format!("water-emit-check-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Temp);

	// Mirror the real `<LandRoot>/Element/<Name>` layout so the emitter
	// resolves the same Land root (and temp typed store) for the sandboxed
	// trees.
	let TempMountain = Temp.join("Element").join("Mountain");

	// Sibling trees Emit writes when their element directory exists: create
	// empty siblings so the sandbox receives them too and each is compared.
	// `Wind` is gone: its generated tree was dead output and `Water Emit` no
	// longer targets it.
	for Name in ["Mountain", "Vine", "Cocoon"] {
		std::fs::create_dir_all(
			Temp.join("Element").join(Name).join("Configuration"),
		)
		.map_err(|Cause| format!("emit check temp dir {Name}: {Cause}"))?;
	}

	// Authored override modules already present in the committed Mountain
	// override tree are inputs to the generated Module/Matrix index (Emit
	// never deletes or overwrites them), so seed them into the sandbox.
	let RealOverride = Emit::Tree::Override::Fn(Mountain, "Mountain")
		.ok_or_else(|| "Emit::Tree does not declare Mountain".to_string())?;

	let TempOverride = Emit::Tree::Override::Fn(&TempMountain, "Mountain")
		.ok_or_else(|| "Emit::Tree does not declare Mountain".to_string())?;

	if RealOverride.is_dir() {
		for Item in Hosted::Walk::Files::Fn(&RealOverride, Some("rs")) {
			let Ok(Relative) = Item.strip_prefix(&RealOverride) else {
				continue;
			};

			let RelativeText =
				Spatial::Path::Relative_Or::Fn(&RealOverride, &Item);

			if RelativeText == "Module.rs"
				|| RelativeText == "Matrix.rs"
				|| RelativeText == "Surfaces.rs"
				|| RelativeText == "Overrides.rs"
			{
				continue;
			}

			Hosted::File::Copy::Fn(&Item, &TempOverride.join(Relative))
				.map_err(|Error| {
					format!("emit check seed override: {Error}")
				})?;
		}
	}

	let Emitted = Emit::Emit::Fn(&TempMountain, WaterDir)
		.map_err(|Error| format!("Emit refused: {}", Error));

	let Emitted = match Emitted {
		Ok(Count) => Count,

		Err(Error) => {
			let _ = std::fs::remove_dir_all(&Temp);

			return Err(Error);
		},
	};

	let mut Diff:Vec<String> = Vec::new();

	let Parent = Mountain.parent().map(|Each| Each.to_path_buf());

	for Name in ["Mountain", "Vine", "Cocoon"] {
		let Some(Contract) = Emit::Tree::For::Fn(Name) else {
			continue;
		};

		let Relative = Path::new(Contract.Generated);

		let Real = match Parent.as_ref() {
			Some(Parent) => Parent.join(Name).join(Relative),

			None => continue,
		};

		let Fake = Temp.join("Element").join(Name).join(Relative);

		// Compare only trees the repository actually carries: an absent
		// committed tree is not a difference.
		if !Real.is_dir() {
			continue;
		}

		super::Compare_Tree::Fn(Name, &Fake, &Real, &mut Diff)?;
	}

	// The Override overlay is copied from the resolved override source into
	// Mountain/Configuration/Override/Water; the directory also carries
	// Mountain's own override files, so compare only when the Water overlay
	// exists.
	if Emit::Emit::Override_Root::Fn(WaterDir).is_dir() {
		if let (Some(Real), Some(Fake)) = (
			Emit::Tree::Override::Fn(Mountain, "Mountain"),

			Emit::Tree::Override::Fn(&TempMountain, "Mountain"),
		) {
			super::Compare_Tree::Fn(
				"Mountain/Override",

				&Fake,

				&Real,

				&mut Diff,
			)?;
		}
	}

	let _ = std::fs::remove_dir_all(&Temp);

	Diff.sort();

	Diff.dedup();

	match Diff.is_empty() {
		true => {
			println!(
				"emit check ok: {Emitted} file(s) match the committed trees"
			);

			Ok(())
		},

		false => {
			Err(format!(
				"emit tree differs from the generator ({}): {}",

				Diff.len(),

				Diff.join(", ")
			))
		},
	}
}

use std::path::Path;
