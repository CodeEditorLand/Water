//! # Water::JSON: JSON file reads and writes (serde_json over Tabular::Json)
//!
//! ## What this is
//!
//! One owner for Water's JSON files: `Read`/`Read_Optional` parse a file with
//! `Tabular::Json`, `Write` renders pretty JSON and writes it through
//! `Water::File`, `Write_Text` renders compact JSON, and `Parse` exposes the
//! shared parser for JSON already in memory.
//!
//! ## What it refuses
//!
//! - Unreadable, unparsable or unwritable JSON: returned as `Err`.

use std::path::Path;

use serde::Serialize;
use serde_json::Value;

/// Parses JSON text (shared `Tabular::Json` owner).
pub fn Parse(Text:&str) -> Result<Value, String> { Tabular::Json::Parse(Text) }

/// Reads and parses a JSON file.
pub fn Read(Path:&Path) -> Result<Value, String> {
	let Text = crate::File::Read(Path)?;

	Tabular::Json::Parse(&Text)
}

/// Reads and parses a JSON file, returning `None` when unreadable or malformed.
pub fn Read_Optional(Path:&Path) -> Option<Value> {
	let Text = crate::File::Read_Optional(Path)?;

	Tabular::Json::Parse_Optional(&Text)
}

/// Renders `Value` as pretty JSON and writes it to `Path`.
pub fn Write<T:Serialize + ?Sized>(Path:&Path, Value:&T) -> Result<(), String> {
	let Text = Tabular::Json::Pretty(Value)?;

	crate::File::Write(Path, &Text)
}

/// Renders `Value` as compact JSON and writes it to `Path`.
pub fn Write_Text<T:Serialize + ?Sized>(Path:&Path, Value:&T) -> Result<(), String> {
	let Text = Tabular::Json::Text(Value)?;

	crate::File::Write(Path, &Text)
}
