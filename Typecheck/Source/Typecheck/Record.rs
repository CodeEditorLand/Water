//! # Typecheck::Typecheck::Record: convert one tsrs diagnostic to JSON
//!
//! ## Contract
//!
//! - `Fn(&Diagnostic) -> serde_json::Value`: records `category`, `code`, `col`,
//!   `file`, `line`, `message` and `source`; uses `(0, 0)` without a file or
//!   position and records the file name only.
//!
//! ## Limits
//!
//! - `file` is the diagnostic's file name only, not its full path; `line` and
//!   `col` are 1-based when present and `0` otherwise.

/// Converts one tsrs diagnostic to the JSON record written to
/// `diagnostics.json`; uses `(0, 0)` without a file or position and records
/// the file name only.
pub(super) fn Fn(Diagnostic:&Diagnostic) -> serde_json::Value {

	let File = Diagnostic.file();

	let (Line, Col) = match (&File, Diagnostic.pos()) {
		(Some(File), Some(Position)) => {
			let (Line, Col) =
				Syntactic::TypeScript::Oxc::Tsrs::Scanner::get_ecma_line_and_utf16_character_of_position(
					&**File, Position,
				);

			(Line + 1, Col + 1)
		},

		_ => (0, 0),
	};

	serde_json::json!({
		"category": Diagnostic.category().name(),
		"code": Diagnostic.code(),
		"col": Col,
		"file": File.as_ref().map(|File| File.file_name().to_string()),
		"line": Line,
		"message": Diagnostic.localize(),
		"source": Diagnostic.source()
	})
}

use Syntactic::TypeScript::Oxc::Tsrs::Ast::Diagnostic;
