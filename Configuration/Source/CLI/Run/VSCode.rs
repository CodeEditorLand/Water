//! # CLI::Run::VSCode: the `VSCode` verb
//!
//! ## Contract
//!
//! - `Fn(Repo: &Path, Root: &Path) -> Result<(), String>`: parses the VS Code
//!   repository (`VSCode::Parse::Fn`, which prefers Rest's declared fact tables
//!   under `Element/Rest/Generated/Fact/` and falls back to the OXC parse),
//!   ensures `Root`, writes `Fabric.json`, `Dictionary.json`, `Protocol.json`
//!   (the protocol inventory including `shapeMethods`, from Rest's
//!   `vscode-protocol.json` or the OXC fallback), `Promoter.json`,
//!   `Parameters.json` and `UI.json` (`Parity::Parity::UI::Generate::Fn` from
//!   `<Repo>/extensions/*/package.json`), and writes one tile into the
//!   repository.
//! - Refuses a parse error (mechanism: `anyhow::Result`) and a malformed
//!   extension package (`VSCode ui: <path>: <error>`).
//!
//! ## Limits
//!
//! - Writes to `Root` even when a later JSON write fails; the JSON writes
//!   ignore their errors.

/// Run `VSCode`: parse the VS Code tree into fabric/dictionary/promoter/
/// parameters.
pub fn Fn(Repo:&Path, Root:&Path) -> Result<(), String> {

	let Report = match crate::VSCode::Parse::Fn(Repo) {
		Ok(Item) => Item,

		Err(Error) => {
			return Err(format!("VSCode parse refused: {}", Error));
		},
	};

	let _ = Hosted::File::Ensure::Fn(Root);

	Parity::Parity::UI::Generate::Fn(Repo, Root)
		.map_err(|Error| format!("VSCode ui: {Error}"))?;

	let SurfaceRow:Vec<&str> = Report
		.Fabric
		.Port
		.iter()
		.filter(|Item| Item.Role == crate::Role::Enum::Surface)
		.map(|Item| Item.ID.as_str())
		.collect();

	let Dictionary = serde_json::json!({ "surfaces": SurfaceRow });

	let mut Rules:Vec<serde_json::Value> = crate::Promoter::Load::Base::Fn()
		.iter()
		.map(|Rule| Rule.To_Value())
		.collect();

	for Surface in SurfaceRow.iter() {
		let Member = Surface.rsplit('/').next().unwrap_or("");

		let Mechanical = Member.starts_with("show")

			|| Member.starts_with("set")

			|| Member.starts_with("log")

			|| Member.starts_with("warn")

			|| Member.starts_with("error");

		Rules.push(serde_json::json!({ "class": if Mechanical { "mechanical" } else { "semantic" }, "match": Surface, "parity": if Mechanical { "nullack" } else { "" }, "template": if Mechanical { "discard-noop" } else { "" } }));
	}

	let Promoter = serde_json::json!({ "rules": Rules });

	let Parameters = serde_json::json!({ "Flow": "flow", "Hook": ["vscode", "builtins", "rpc", "child_process"], "MaxDepth": 8, "MaxEvents": 100000, "Surface": SurfaceRow, "Weave": "R3" });

	let FabricJSON = serde_json::json!({ "members": Report.Members, "namespaces": Report.Namespaces, "ports": Report.Fabric.Port.len(), "shapes": Report.Shapes, "weaves": Report.Fabric.Weave.len(), "wires": Report.Fabric.Wire.len() });

	let _ = Hosted::JSON::Write::Fn(&Root.join("Fabric.json"), &FabricJSON);

	let _ = Hosted::JSON::Write::Fn(&Root.join("Dictionary.json"), &Dictionary);

	let _ =
		Hosted::JSON::Write::Fn(&Root.join("Protocol.json"), &Report.Protocol);

	let _ = Hosted::JSON::Write::Fn(&Root.join("Promoter.json"), &Promoter);

	let _ = Hosted::JSON::Write::Fn(&Root.join("Parameters.json"), &Parameters);

	let SurfaceID = SurfaceRow
		.iter()
		.find(|Item| **Item == "VSCodeAPI/workspace/openTextDocument")
		.or_else(|| SurfaceRow.first())
		.map(|Item| Item.to_string())
		.unwrap_or_default();

	if !SurfaceID.is_empty() {
		let Wafer = crate::Wafer::Struct::New("R3", &SurfaceID);

		let Wafer =
			crate::Wafer::Transition::Fn(&Wafer, "Observe", "vscode-parse")
				.unwrap_or(Wafer);

		let Tile = crate::Tile::From::Fn(&Wafer);

		let Repository = crate::Repository::Handle::Struct::New(Root);

		let Outcome = crate::Repository::Write::Fn(&Repository, &Tile)
			.unwrap_or_else(|Error| Error);

		println!("tile {} -> {} digest={}", Tile.ID, Outcome, Tile.Digest);
	}

	println!(
		"wrote {}/Dictionary.json, Protocol.json, Promoter.json, \
		 Parameters.json",
		Root.display()
	);

	Ok(())
}

use std::path::Path;
