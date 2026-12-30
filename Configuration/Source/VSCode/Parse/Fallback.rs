//! # VSCode::Parse::Fallback: full OXC parse path
//!
//! ## Contract
//!
//! - `Fn(Repo:&Path) -> Result<(Inventory::Dts::Struct,
//!   Vec<Shape::Method::Struct>, Vec<Schema::Schema::API::Struct>,
//!   Inventory::Protocol::Struct), String>`: parses `vscode.d.ts`, the
//!   language-feature sources and `extHost.protocol.ts` with the OXC schema
//!   parser, plus the schema `API` functions from `vscode.d.ts`.
//! - `MUST` refuse a missing or unreadable source with the file label
//!   (mechanism: `Result` from `Hosted::File::Read::Fn` mapped to `String`).
//!
//! ## Limits
//!
//! - Reads `languageFeatures.ts` and `extHost.api.impl.ts` only when both
//!   exist; otherwise returns an empty method list.

pub(super) fn Fn(
	Repo:&Path,
) -> Result<
	(
		Schema::Schema::Inventory::Dts::Struct,

		Vec<Schema::Schema::Shape::Method::Struct>,

		Vec<Schema::Schema::API::Struct>,

		Schema::Schema::Inventory::Protocol::Struct,
	),

	String,

> {

	let DtsPath = Repo.join("src/vscode-dts/vscode.d.ts");

	let DtsText = Hosted::File::Read::Fn(&DtsPath)
		.map_err(|Error| format!("vscode.d.ts: {}", Error))?;

	let Dts = Schema::Schema::Inventory::Parse::Fn(&DtsText, &DtsPath)?;

	let LanguageFeatures = Repo
		.join("src")
		.join("vs")
		.join("editor")
		.join("common")
		.join("services")
		.join("languageFeatures.ts");

	let ExtHost = Repo
		.join("src")
		.join("vs")
		.join("workbench")
		.join("api")
		.join("common")
		.join("extHost.api.impl.ts");

	// The schema parser reads `languageFeatures.ts` and `extHost.api.impl.ts`,
	// which expose proposed-API language methods (for example
	// `registerMultiDocumentHighlightProvider`) whose declarations live in
	// `vscode.proposed.*.d.ts` rather than `vscode.d.ts`. Fixture trees without
	// the schema sources keep the vscode.d.ts-only surface set.
	let Methods = if LanguageFeatures.is_file() && ExtHost.is_file() {
		Schema::Schema::Parse::Fn(&LanguageFeatures, &ExtHost)?.Methods
	} else {
		Vec::new()
	};

	// `vscode.d.ts` also declares bare namespaces (`namespace comments`), whose
	// functions the Dts inventory does not list as exported surfaces; the
	// schema API parser includes them so the dictionary stays complete.
	let API = Schema::Schema::Parse::API::Fn(&DtsPath)?;

	let ProtocolPath =
		Repo.join("src/vs/workbench/api/common/extHost.protocol.ts");

	let ProtocolText = Hosted::File::Read::Fn(&ProtocolPath)
		.map_err(|Error| format!("extHost.protocol.ts: {}", Error))?;

	Ok((
		Dts,

		Methods,

		API,

		Schema::Schema::Inventory::Parse::Protocol::Fn(
			&ProtocolText,

			&ProtocolPath,
		)?,
	))
}

use std::path::Path;
