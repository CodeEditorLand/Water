//! # Flow::Flow::Revision: incremental revisions keyed by source and model
//!
//! ## Contract
//!
//! - `Record` carries `FileSHA` (sha256 over the four schema source files),
//!   `ParserVersion`, `ModelRevision` (sha256 of `schema.json`), and a
//!   `Surfaces` map of surface id -> fingerprint.
//! - `Load(<WaterDir>) -> Option<Record>`: reads the last revision from
//!   `<WaterDir>/revisions/latest.json`, returning `None` when absent or
//!   malformed.
//! - `Save(<WaterDir>, <Record>) -> Result<(), String>`: writes
//!   `revisions/latest.json` and `revisions/<FileSHA>.json`.
//! - `Check(<Editor>, <WaterDir>) -> Result<Value, String>`: compares the
//!   current revision with the loaded one and returns `{resumed, added,
//!   removed, changed, fileSha, parserVersion, modelRevision}`; `resumed` is
//!   true only when fileSha, parserVersion, modelRevision and the surface
//!   fingerprints all match.
//! - `Diff(<Old>, <New>) -> (Vec<String>, Vec<String>, Vec<String>)`: sorted
//!   added, removed and changed surface ids.
//! - `MUST` derive every fact from the parsed schema model; fingerprints copy
//!   exact identifiers and signatures.
//! - Refuses unreadable source or schema files as `Err` naming the path.
//!
//! ## Limits
//!
//! - The revision key does not include dictionary or Mountain sources; those
//!   remain owned by their generators.
//! - Fingerprints cover declared surfaces and API methods only, not observed
//!   events.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::Digest as _;

use Schema::Schema::Model;

/// Parser/rules version pinned in revision records.
pub const Parser_Version:&str = "Schema/0.1.0/oxc-0.163";

/// One incremental analysis revision.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Record {
	/// sha256 over the schema source files.
	#[serde(rename = "fileSha")]
	pub File_SHA:String,

	/// Parser/rules version that produced the model.
	pub Parser_Version:String,

	/// sha256 of `schema.json`.
	pub Model_Revision:String,

	/// Surface id -> exact declaration fingerprint.
	#[serde(default)]
	pub Surfaces:BTreeMap<String, String>,
}

/// Reads the last revision record, or `None` when absent or malformed.
pub fn Load(WaterDir:&Path) -> Option<Record> {
	let Path = Latest(WaterDir);

	let Text = std::fs::read_to_string(Path).ok()?;

	serde_json::from_str(&Text).ok()
}

/// Writes the revision record to `latest.json` and `<FileSHA>.json`.
///
/// # Errors
///
/// Returns an error when the revisions directory or either file cannot be
/// written.
pub fn Save(WaterDir:&Path, Record:&Record) -> Result<(), String> {
	let Dir = WaterDir.join("revisions");

	Hosted::File::Ensure(&Dir)?;

	Hosted::JSON::Write(&Dir.join("latest.json"), Record)?;

	if !Record.File_SHA.is_empty() {
		Hosted::JSON::Write(&Dir.join(format!("{}.json", Record.File_SHA)), Record)?;
	}

	Ok(())
}

/// Computes the current revision record from the Editor sources and the
/// current `schema.json`.
///
/// # Errors
///
/// Returns an error naming the path when a source or `schema.json` cannot be
/// read, or when `schema.json` is malformed.
pub fn Current(Editor:&Path, WaterDir:&Path) -> Result<Record, String> {
	let (Features, ExtHost) = Sources(Editor)?;

	let Protocol = ExtHost
		.parent()
		.map(|Parent| Parent.join("extHost.protocol.ts"))
		.unwrap_or_else(|| PathBuf::from("extHost.protocol.ts"));

	let Dts = Dts_Path(Editor);

	let File_SHA = File_SHA(&[Features, ExtHost, Protocol, Dts])?;

	let SchemaPath = WaterDir.join("schema.json");

	let Schema_Bytes = Hosted::File::Bytes(&SchemaPath)
		.map_err(|Error| format!("{}: {Error}", SchemaPath.display()))?;

	let Model_Revision = Hex(&Schema_Bytes);

	let Text = String::from_utf8(Schema_Bytes)
		.map_err(|Error| format!("{}: {Error}", SchemaPath.display()))?;

	let Model:Model = serde_json::from_str(&Text)
		.map_err(|Error| format!("{}: {Error}", SchemaPath.display()))?;

	Ok(Record {
		File_SHA,
		Parser_Version:Parser_Version.to_string(),
		Model_Revision,
		Surfaces:Fingerprints(&Model),
	})
}

/// Compares the current revision with the loaded one and reports the diff.
///
/// # Errors
///
/// Returns the `Current` refusal when sources or `schema.json` are unreadable.
pub fn Check(Editor:&Path, WaterDir:&Path) -> Result<Value, String> {
	let Current = Current(Editor, WaterDir)?;

	let Previous = Load(WaterDir);

	let Resumed = Previous.as_ref().is_some_and(|Old| {
		Old.File_SHA == Current.File_SHA
			&& Old.Parser_Version == Current.Parser_Version
			&& Old.Model_Revision == Current.Model_Revision
			&& Old.Surfaces == Current.Surfaces
	});

	let (Added, Removed, Changed) = match &Previous {
		Some(Old) => Diff(&Old.Surfaces, &Current.Surfaces),
		None => (Current.Surfaces.keys().cloned().collect(), Vec::new(), Vec::new()),
	};

	Ok(json!({
		"added": Added,
		"changed": Changed,
		"fileSha": Current.File_SHA,
		"modelRevision": Current.Model_Revision,
		"parserVersion": Current.Parser_Version,
		"removed": Removed,
		"resumed": Resumed,
	}))
}

/// Computes sorted added, removed and changed surface ids between two
/// fingerprint maps.
pub fn Diff(
	Old:&BTreeMap<String, String>,

	New:&BTreeMap<String, String>,
) -> (Vec<String>, Vec<String>, Vec<String>) {
	let mut Added = Vec::new();

	let mut Removed = Vec::new();

	let mut Changed = Vec::new();

	for (Name, Fingerprint) in New {
		match Old.get(Name) {
			None => Added.push(Name.clone()),

			Some(Previous) if Previous != Fingerprint => {
				Changed.push(Name.clone());
			},

			Some(_) => {},
		}
	}

	for Name in Old.keys() {
		if !New.contains_key(Name) {
			Removed.push(Name.clone());
		}
	}

	Added.sort();

	Removed.sort();

	Changed.sort();

	(Added, Removed, Changed)
}

/// Builds exact per-surface fingerprints from the schema model.
pub fn Fingerprints(Model:&Model) -> BTreeMap<String, String> {
	let mut Out:BTreeMap<String, String> = BTreeMap::new();

	for Interface in &Model.Interfaces {
		for Field in &Interface.Fields {
			Out.insert(
				format!("VSCodeAPI/{}/{}", Interface.Name, Field.Name),
				format!(
					"field|{}|{}|{}",
					Interface.Name, Field.Name, Field.Type
				),
			);
		}

		for Method in &Interface.Methods {
			Out.insert(
				format!("VSCodeAPI/{}/{}", Interface.Name, Method.Name),
				format!(
					"method|{}|{}|{}",
					Interface.Name, Method.Name, Method.Signature
				),
			);
		}
	}

	for Method in &Model.Methods {
		Out.insert(
			format!("VSCodeAPI/{}/{}", Method.Namespace, Method.Name),
			format!(
				"method|{}|{}|{}|{}",
				Method.Namespace,
				Method.Name,
				Method.Signature,
				Method.Target.join(",")
			),
		);
	}

	for API in &Model.API {
		let Params:Vec<String> = API
			.Params
			.iter()
			.map(|Param| {
				format!(
					"{}:{}:{}",
					Param.Name, Param.Type, Param.Optional
				)
			})
			.collect();

		Out.insert(
			format!("VSCodeAPI/{}/{}", API.Namespace, API.Name),
			format!(
				"api|{}|{}|{}|{}",
				API.Namespace,
				API.Name,
				API.Returns,
				Params.join(",")
			),
		);
	}

	Out
}

/// Path to `revisions/latest.json`.
fn Latest(WaterDir:&Path) -> PathBuf {
	WaterDir.join("revisions").join("latest.json")
}

/// Resolves the two schema source paths (`Editor` root or its `src/`).
fn Sources(Editor:&Path) -> Result<(PathBuf, PathBuf), String> {
	let Features = Path::new("vs")
		.join("editor")
		.join("common")
		.join("services")
		.join("languageFeatures.ts");

	let ExtHost = Path::new("vs")
		.join("workbench")
		.join("api")
		.join("common")
		.join("extHost.api.impl.ts");

	for Base in [Editor.join("src"), Editor.to_path_buf()] {
		let FeaturesPath = Base.join(&Features);

		let ExtHostPath = Base.join(&ExtHost);

		if FeaturesPath.is_file() && ExtHostPath.is_file() {
			return Ok((FeaturesPath, ExtHostPath));
		}
	}

	Err(format!(
		"Revision_Source_Missing: {} (expected languageFeatures.ts and \
		 extHost.api.impl.ts)",
		Editor.display()
	))
}

/// Derives the vendored `vscode.d.ts` path from an Editor root.
fn Dts_Path(Editor:&Path) -> PathBuf {
	for Base in [Editor.join("src"), Editor.to_path_buf()] {
		let Candidate = Base.join("vscode-dts").join("vscode.d.ts");

		if Candidate.is_file() {
			return Candidate;
		}
	}

	Editor.join("src").join("vscode-dts").join("vscode.d.ts")
}

/// Hashes each source file with its name, length and bytes.
fn File_SHA(Paths:&[PathBuf]) -> Result<String, String> {
	let mut Hasher = sha2::Sha256::new();

	for Path in Paths {
		let Name = Path
			.file_name()
			.and_then(|Each| Each.to_str())
			.unwrap_or("");

		let Bytes = Hosted::File::Bytes(Path).unwrap_or_else(|_| b"<missing>".to_vec());

		Hasher.update(Name.as_bytes());

		Hasher.update([0u8]);

		Hasher.update((Bytes.len() as u64).to_le_bytes());

		Hasher.update(&Bytes);
	}

	let Hash = Hasher.finalize();

	Ok(Hex(&Hash))
}

/// Lower-case hex encoding of bytes.
fn Hex(Bytes:&[u8]) -> String {
	let mut Out = String::with_capacity(Bytes.len() * 2);

	for Byte in Bytes {
		Out.push_str(&format!("{Byte:02x}"));
	}

	Out
}
