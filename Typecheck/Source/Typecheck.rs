//! # Typecheck::Typecheck: enhanced type-checking with tsrs (library, not a CLI)
//!
//! ## Contract
//!
//! - `Check::Fn(<Dir>) -> Result<serde_json::Value, String>`: runs
//!   `tsrs_execute::execute::command_line(&ctx, sys, ["--noEmit", "-p",
//!   tsconfig])` in-process with a `Capturing::Struct` system whose
//!   `diagnostic_sink` collects diagnostics as structured records (`file`,
//!   `line`, `col`, `code`, `category`, `source`, `message`; line and col are
//!   1-based), writes `<Dir>/diagnostics.json` through `Hosted::JSON`, and
//!   returns the report.
//! - `Fn::Fn(<Dir>) -> Result<String, String>`: calls `Check::Fn` and returns
//!   an empty string when the report is `ok`, otherwise
//!   `tsrs:<status>:<count>:<path>`.
//! - `Summary::Fn(<Path>) -> Result<Value, String>`: reads an existing
//!   `diagnostics.json` report and returns a deterministic summary with
//!   `present`, `digest`, `count`, `ok`, `status`, `rowsTotal`, `truncated` and
//!   the first `SUMMARY_ROWS::Const` diagnostics sorted canonically; an absent
//!   file returns `present:false` with a null digest.
//! - `MUST` use the same tsrs entry the CLI uses without spawning a process.
//! - Refuses a missing `tsconfig.json` (`Config_Missing:<path>`) and a failed
//!   `diagnostics.json` write (mechanism: `Result`); `Fn::Fn` additionally
//!   refuses a non-`Success` status or diagnostics with the formatted status,
//!   count and report path (mechanism: `Result`).
//!
//! ## Limits
//!
//! - The structured report is still written when diagnostics are present or the
//!   run fails; `Check::Fn` returns `Ok` for those cases.
//! - The `file` field is the diagnostic's file name only, not its full path;
//!   `line` and `col` are `0` when the diagnostic has no file or position.
//! - Each `Check::Fn` leaks one `Capturing::Struct` system via `Box::leak`;
//!   tsrs keeps process-wide state, so tests serialize with a lock.
//!
//! Cohesive mechanism: `Check::Fn` and `Fn::Fn` share the tsrs run and report,
//! with private `Capturing` (its `New` and `ImplSystem` leaves) and
//! `Record::Fn` helpers beside them.

pub mod Check;

pub mod Fn;

pub mod Summary;

mod Capturing;

mod Record;

mod Sink;

mod SUMMARY_ROWS;

/// Checks config refusal, structured diagnostic output and a clean project.
#[cfg(test)]
mod Tests {
	/// Unique suffix counter for scratch directories.
	static Counter:AtomicUsize = AtomicUsize::new(0);

	/// Serializes tests that run tsrs, which keeps process-wide state.
	static Lock:Mutex<()> = Mutex::new(());

	/// Creates an empty scratch directory for a test.
	fn Scratch(Name:&str) -> std::path::PathBuf {
		let Dir = std::env::temp_dir().join(format!(
			"Typecheck-{}-{}-{}",

			std::process::id(),

			Name,

			Counter.fetch_add(1, Ordering::SeqCst)
		));

		let _ = std::fs::remove_dir_all(&Dir);

		std::fs::create_dir_all(&Dir).unwrap();

		Dir
	}

	/// Writes a minimal strict `tsconfig.json` and `Main.ts` into `Root`.
	fn Project(Root:&std::path::Path, Source:&str) {
		JSON::Write::Fn(
			&Root.join("tsconfig.json"),

			&serde_json::json!({
				"compilerOptions": {
					"module": "ESNext",
					"noEmit": true,
					"skipLibCheck": true,
					"strict": true,
					"target": "ES2020",
					"types": []
				},
				"include": ["*.ts"]
			}),
		)
		.unwrap();

		Hosted::File::Write::Fn(&Root.join("Main.ts"), Source).unwrap();
	}

	/// Asserts a missing `tsconfig.json` returns `Config_Missing:`.
	#[test]
	fn Config_Missing() {
		let Root = Scratch("missing");

		assert!(
			matches!(Fn::Fn(&Root), Err(Error) if Error.starts_with("Config_Missing:"))
		);

		let _ = std::fs::remove_dir_all(&Root);
	}

	/// Asserts TS2322 is recorded with file, 1-based line/col, category and
	/// message, the report is written, and `Fn::Fn` refuses with `tsrs:`
	/// status.
	#[test]
	fn Diagnostics_Are_Written_As_Structured_JSON() {
		let _Guard = Lock.lock().unwrap_or_else(|Error| Error.into_inner());

		let Root = Scratch("error");

		Project(&Root, "export const Value: number = \"not a number\";\n");

		let Report = Check::Fn(&Root).unwrap();

		assert_eq!(Report["ok"].as_bool(), Some(false));

		assert!(
			Report["status"]
				.as_str()
				.is_some_and(|Status| Status.starts_with("DiagnosticsPresent"))
		);

		let Written:serde_json::Value =
			JSON::Read::Fn(&Root.join("diagnostics.json")).unwrap();

		assert_eq!(Written, Report);

		let Diagnostics = Written["diagnostics"].as_array().unwrap();

		assert!(!Diagnostics.is_empty());

		let Typed = Diagnostics
			.iter()
			.find(|Each| Each["code"].as_i64() == Some(2322))
			.expect("expected TS2322");

		assert!(
			Typed["file"]
				.as_str()
				.is_some_and(|File| File.ends_with("Main.ts"))
		);

		assert_eq!(Typed["line"].as_u64(), Some(1));

		assert!(Typed["col"].as_u64().is_some_and(|Col| Col >= 1));

		assert_eq!(Typed["category"].as_str(), Some("error"));

		assert!(
			Typed["message"]
				.as_str()
				.is_some_and(|Message| !Message.is_empty())
		);

		assert!(
			Fn::Fn(&Root).unwrap_err().starts_with("tsrs:DiagnosticsPresent")
		);

		let _ = std::fs::remove_dir_all(&Root);
	}

	/// Asserts a clean project returns an empty string and writes `ok: true`
	/// with zero diagnostics.
	#[test]
	fn Clean_Project_Has_No_Diagnostics() {
		let _Guard = Lock.lock().unwrap_or_else(|Error| Error.into_inner());

		let Root = Scratch("clean");

		Project(&Root, "export const Value: number = 1;\n");

		assert_eq!(Fn::Fn(&Root), Ok(String::new()));

		let Written:serde_json::Value =
			JSON::Read::Fn(&Root.join("diagnostics.json")).unwrap();

		assert_eq!(Written["ok"].as_bool(), Some(true));

		assert_eq!(Written["count"].as_u64(), Some(0));

		assert_eq!(Written["diagnostics"].as_array().map(Vec::len), Some(0));

		let _ = std::fs::remove_dir_all(&Root);
	}

	/// Asserts `Summary::Fn` reports an absent report, then digests and bounds
	/// a written diagnostics report deterministically.
	#[test]
	fn Summary_Reads_Diagnostics_Report_And_Absent_Is_Empty() {
		let _Guard = Lock.lock().unwrap_or_else(|Error| Error.into_inner());

		let Root = Scratch("summary");

		let Path = Root.join("diagnostics.json");

		let Absent = Summary::Fn(&Path).unwrap();

		assert_eq!(Absent["present"].as_bool(), Some(false));

		assert!(Absent["digest"].is_null());

		assert_eq!(Absent["status"].as_str(), Some("absent"));

		Project(&Root, "export const Value: number = \"not a number\";\n");

		Check::Fn(&Root).unwrap();

		let Summary_Value = Summary::Fn(&Path).unwrap();

		assert_eq!(Summary_Value["present"].as_bool(), Some(true));

		assert_eq!(Summary_Value["ok"].as_bool(), Some(false));

		assert_eq!(
			Summary_Value["digest"].as_str(),

			Some(Hosted::Digest::File::Fn(&Path).unwrap().as_str())
		);

		assert!(Summary_Value["count"].as_u64().unwrap_or(0) >= 1);

		assert_eq!(
			Summary_Value["rows"].as_array().map(Vec::len),

			Summary_Value["rowsTotal"]
				.as_u64()
				.map(|Total| Total.min(64) as usize)
		);

		let _ = std::fs::remove_dir_all(&Root);
	}

	use std::sync::{
		Mutex,
		atomic::{AtomicUsize, Ordering},
	};

	use Hosted::JSON;

	use super::*;
}
