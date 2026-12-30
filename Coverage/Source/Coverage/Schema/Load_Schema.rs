//! # Coverage::Coverage::Schema::Load_Schema: load the schema model
//!
//! ## Contract
//!
//! - `Fn(WaterDir, Editor) -> Result<Model, String>`: reads
//!   `<WaterDir>/Schema.json` when present, otherwise parses the Editor's
//!   vendored `languageFeatures.ts` and `extHost.api.impl.ts` via `Schema`.
//! - Refuses a missing or malformed schema and an Editor missing the two schema
//!   TypeScript sources (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Delegates path resolution to `Editor_Paths::Fn`.

/// Reads `<WaterDir>/Schema.json` when present, otherwise parses the Editor's
/// vendored `languageFeatures.ts` and `extHost.api.impl.ts` via `Schema`.
pub(crate) fn Fn(WaterDir:&Path, Editor:&Path) -> Result<Model, String> {

	let SchemaPath = WaterDir.join("Schema.json");

	if SchemaPath.is_file() {
		return Core::Input::Schema::Fn(WaterDir);
	}

	let (Features, ExtHost) = super::Editor_Paths::Fn(Editor)?;

	Schema::Schema::Parse::Fn(&Features, &ExtHost)
}

use std::path::Path;

use Schema::Schema::Shape::Model::Struct as Model;
