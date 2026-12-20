//! # Typecheck::Typecheck: enhanced type-checking with tsrs (library, not a CLI)
//!
//! ## Contract
//!
//! - `Check(<Dir>) -> Result<serde_json::Value, String>`: runs
//!   `tsrs_execute::execute::command_line(&ctx, sys, ["--noEmit", "-p",
//!   tsconfig])` in-process with a `Capturing` system whose `diagnostic_sink`
//!   collects diagnostics as structured records (`file`, `line`, `col`, `code`,
//!   `category`, `source`, `message`; line and col are 1-based), writes
//!   `<Dir>/diagnostics.json` through `Hosted::JSON`, and returns the report.
//! - `Fn(<Dir>) -> Result<String, String>`: calls `Check` and returns an empty
//!   string when the report is `ok`, otherwise `tsrs:<status>:<count>:<path>`.
//! - `Summary(<Path>) -> Result<Value, String>`: reads an existing
//!   `diagnostics.json` report and returns a deterministic summary with
//!   `present`, `digest`, `count`, `ok`, `status`, `rowsTotal`, `truncated` and
//!   the first 64 diagnostics sorted canonically; an absent file returns
//!   `present:false` with a null digest.
//! - `MUST` use the same tsrs entry the CLI uses without spawning a process.
//! - Refuses a missing `tsconfig.json` (`Config_Missing:<path>`) and a failed
//!   `diagnostics.json` write (mechanism: `Result`); `Fn` additionally refuses
//!   a non-`Success` status or diagnostics with the formatted status, count and
//!   report path (mechanism: `Result`).
//!
//! ## Limits
//!
//! - The structured report is still written when diagnostics are present or the
//!   run fails; `Check` returns `Ok` for those cases.
//! - The `file` field is the diagnostic's file name only, not its full path;
//!   `line` and `col` are `0` when the diagnostic has no file or position.
//! - Each `Check` leaks one `Capturing` system via `Box::leak`; tsrs keeps
//!   process-wide state, so tests serialize with a lock.
//!
//! Cohesive mechanism: `Check` and `Fn` share the tsrs run and report, with
//! private `Capturing` and `Record` helpers beside them.

use std::{
	io::Write,
	path::Path,
	sync::{Arc, Mutex},
	time::{Duration, Instant},
};

use Hosted::JSON;

use tsrs_ast::Diagnostic;

use tsrs_core::{P, context::Context};

use tsrs_execute::{
	execute,
	sys,
	tsc,
	tsc::{ExitStatus, ReadWriteCloser, System},
};

use tsrs_vfs::FS;

/// Shared callback type for collected diagnostics.
type Sink = Box<dyn Fn(P<Diagnostic>) + Send + Sync>;

/// A `tsrs_execute::tsc::System` that delegates to the OS system but collects
/// diagnostics through `diagnostic_sink` as structured JSON records.
struct Capturing {

	/// The OS system that answers every other `System` method.
	Inner:sys::OsSys,

	/// Records pushed by the diagnostic sink.
	Collected:Arc<Mutex<Vec<serde_json::Value>>>,

	/// The sink closure handed to tsrs.
	Sink:Sink,
}

impl Capturing {

	/// Creates a capturing system with an empty diagnostic store.
	fn New() -> Self {
		let Collected = Arc::new(Mutex::new(Vec::new()));

		let Target = Arc::clone(&Collected);

		let Sink:Sink = Box::new(move |Diagnostic| {
			Target.lock().unwrap().push(Record(&Diagnostic));
		});

		Self { Inner:sys::new_system(), Collected, Sink }
	}
}

impl System for Capturing {

	fn fs(&self) -> Arc<dyn FS> { self.Inner.fs() }

	fn default_library_path(&self) -> &str { self.Inner.default_library_path() }

	fn get_current_directory(&self) -> &str {
		self.Inner.get_current_directory()
	}

	fn write(&self, Text:&str) { self.Inner.write(Text); }

	fn flush(&self) { self.Inner.flush(); }

	fn write_output_is_tty(&self) -> bool { self.Inner.write_output_is_tty() }

	fn get_environment_variable(&self, Name:&str) -> Option<String> {
		self.Inner.get_environment_variable(Name)
	}

	fn spawn(
		&self,

		Command:&[String],

		Dir:&str,

		Stderr:Option<Box<dyn Write + Send>>,
	) -> Result<ReadWriteCloser, String> {
		self.Inner.spawn(Command, Dir, Stderr)
	}

	fn now(&self) -> Instant { self.Inner.now() }

	fn since_start(&self) -> Duration { self.Inner.since_start() }

	fn diagnostic_sink(&self) -> Option<&(dyn Fn(P<Diagnostic>) + Sync)> {
		Some(self.Sink.as_ref() as &(dyn Fn(P<Diagnostic>) + Sync))
	}
}

/// Converts one tsrs diagnostic to the JSON record written to
/// `diagnostics.json`; uses `(0, 0)` without a file or position and records
/// the file name only.
fn Record(Diagnostic:&Diagnostic) -> serde_json::Value {

	let File = Diagnostic.file();

	let (Line, Col) = match (&File, Diagnostic.pos()) {
		(Some(File), Some(Position)) => {
			let (Line, Col) =
				tsrs_scanner::get_ecma_line_and_utf16_character_of_position(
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

/// Type-checks `Dir/tsconfig.json` with tsrs, writes `<Dir>/diagnostics.json`
/// and returns the structured report.
///
/// # Errors
///
/// Returns `Config_Missing:<path>` when `<Dir>/tsconfig.json` is missing, or a
/// JSON write error when `diagnostics.json` cannot be written.
pub fn Check(Dir:&Path) -> Result<serde_json::Value, String> {

	let Config = Dir.join("tsconfig.json");

	if !Config.is_file() {
		return Err(format!("Config_Missing:{}", Config.display()));
	}

	let System:&'static Capturing = Box::leak(Box::new(Capturing::New()));

	let (Ctx, _Cancel) = Context::background().with_cancel();

	let Result = execute::command_line(
		&Ctx,

		System,

		vec![
			"--noEmit".to_string(),

			"-p".to_string(),

			Config.to_string_lossy().to_string(),
		],
	);

	tsc::System::flush(System);

	let Succeeded = Result.status == ExitStatus::Success;

	let Diagnostics = System.Collected.lock().unwrap().clone();

	let Report = serde_json::json!({
		"count": Diagnostics.len(),
		"diagnostics": Diagnostics,
		"dir": Dir.to_string_lossy(),
		"ok": Succeeded,
		"status": format!("{:?}", Result.status),
		"tsconfig": Config.to_string_lossy()
	});

	JSON::Write(&Dir.join("diagnostics.json"), &Report)?;

	Ok(Report)
}

/// Maximum diagnostic rows copied into a `Summary`.
const SUMMARY_ROWS:usize = 64;

/// Reads an existing `diagnostics.json` report and returns a deterministic
/// summary with its digest, counts, status and bounded sorted rows.
///
/// # Errors
///
/// Returns a path-prefixed error when the report is unreadable, not UTF-8 or
/// malformed JSON.
pub fn Summary(Path:&Path) -> Result<serde_json::Value, String> {

	if !Path.is_file() {
		return Ok(serde_json::json!({
			"count": 0,
			"digest": null,
			"ok": false,
			"present": false,
			"rows": [],
			"rowsTotal": 0,
			"status": "absent",
			"truncated": false
		}));
	}

	let Bytes = Hosted::File::Bytes(Path)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	let Digest = Hosted::Digest::Bytes_Fn(&Bytes);

	let Text = String::from_utf8(Bytes)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	let Report = JSON::Parse(&Text)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	let Diagnostics = Report
		.get("diagnostics")
		.and_then(|Item| Item.as_array())
		.cloned()
		.unwrap_or_default();

	let mut Rows:Vec<serde_json::Value> = Diagnostics;

	Rows.sort_by_key(|Row| serde_json::to_string(Row).unwrap_or_default());

	let Rows_Total = Rows.len();

	let Truncated = Rows_Total > SUMMARY_ROWS;

	Rows.truncate(SUMMARY_ROWS);

	let Count = Report
		.get("count")
		.and_then(|Item| Item.as_u64())
		.unwrap_or(Rows_Total as u64);

	let Ok_Flag =
		Report.get("ok").and_then(|Item| Item.as_bool()).unwrap_or(false);

	let Status = Report
		.get("status")
		.and_then(|Item| Item.as_str())
		.unwrap_or("Unknown")
		.to_string();

	Ok(serde_json::json!({
		"count": Count,
		"digest": Digest,
		"ok": Ok_Flag,
		"present": true,
		"rows": Rows,
		"rowsTotal": Rows_Total,
		"status": Status,
		"truncated": Truncated
	}))
}

/// Type-checks `Dir/tsconfig.json` with tsrs (in-process).
///
/// # Errors
///
/// Returns `Config_Missing:<path>` or the report write error from `Check`, or
/// `tsrs:<status>:<count>:<diagnostics.json path>` when the run is not `ok`.
pub fn Fn(Dir:&Path) -> Result<String, String> {

	let Report = Check(Dir)?;

	if Report["ok"].as_bool().unwrap_or(false) {
		Ok(String::new())
	} else {
		let Status = Report["status"].as_str().unwrap_or("Unknown");

		let Count = Report["count"].as_u64().unwrap_or(0);

		Err(format!(
			"tsrs:{}:{}:{}",

			Status,

			Count,

			Dir.join("diagnostics.json").display()
		))
	}
}

/// Checks config refusal, structured diagnostic output and a clean project.
#[cfg(test)]
mod Tests {
	use std::sync::atomic::{AtomicUsize, Ordering};

	use super::*;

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
		JSON::Write(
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

		Hosted::File::Write(&Root.join("Main.ts"), Source).unwrap();
	}

	/// Asserts a missing `tsconfig.json` returns `Config_Missing:`.
	#[test]
	fn Config_Missing() {
		let Root = Scratch("missing");

		assert!(
			matches!(Fn(&Root), Err(Error) if Error.starts_with("Config_Missing:"))
		);

		let _ = std::fs::remove_dir_all(&Root);
	}

	/// Asserts TS2322 is recorded with file, 1-based line/col, category and
	/// message, the report is written, and `Fn` refuses with `tsrs:` status.
	#[test]
	fn Diagnostics_Are_Written_As_Structured_JSON() {
		let _Guard = Lock.lock().unwrap_or_else(|Error| Error.into_inner());

		let Root = Scratch("error");

		Project(&Root, "export const Value: number = \"not a number\";\n");

		let Report = Check(&Root).unwrap();

		assert_eq!(Report["ok"].as_bool(), Some(false));

		assert!(
			Report["status"]
				.as_str()
				.is_some_and(|Status| Status.starts_with("DiagnosticsPresent"))
		);

		let Written:serde_json::Value =
			JSON::Read(&Root.join("diagnostics.json")).unwrap();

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

		let Refused = Fn(&Root).unwrap_err();

		assert!(Refused.starts_with("tsrs:DiagnosticsPresent"));

		let _ = std::fs::remove_dir_all(&Root);
	}

	/// Asserts a clean project returns an empty string and writes `ok: true`
	/// with zero diagnostics.
	#[test]
	fn Clean_Project_Has_No_Diagnostics() {
		let _Guard = Lock.lock().unwrap_or_else(|Error| Error.into_inner());

		let Root = Scratch("clean");

		Project(&Root, "export const Value: number = 1;\n");

		assert_eq!(Fn(&Root), Ok(String::new()));

		let Written:serde_json::Value =
			JSON::Read(&Root.join("diagnostics.json")).unwrap();

		assert_eq!(Written["ok"].as_bool(), Some(true));

		assert_eq!(Written["count"].as_u64(), Some(0));

		assert_eq!(Written["diagnostics"].as_array().map(Vec::len), Some(0));

		let _ = std::fs::remove_dir_all(&Root);
	}

	/// Asserts `Summary` reports an absent report, then digests and bounds a
	/// written diagnostics report deterministically.
	#[test]
	fn Summary_Reads_Diagnostics_Report_And_Absent_Is_Empty() {
		let _Guard = Lock.lock().unwrap_or_else(|Error| Error.into_inner());

		let Root = Scratch("summary");

		let Path = Root.join("diagnostics.json");

		let Absent = Summary(&Path).unwrap();

		assert_eq!(Absent["present"].as_bool(), Some(false));

		assert!(Absent["digest"].is_null());

		assert_eq!(Absent["status"].as_str(), Some("absent"));

		Project(&Root, "export const Value: number = \"not a number\";\n");

		Check(&Root).unwrap();

		let Summary_Value = Summary(&Path).unwrap();

		assert_eq!(Summary_Value["present"].as_bool(), Some(true));

		assert_eq!(Summary_Value["ok"].as_bool(), Some(false));

		assert_eq!(
			Summary_Value["digest"].as_str(),

			Some(Hosted::Digest::File(&Path).unwrap().as_str())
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
}
