//! # WaterTypecheck::Typecheck: enhanced type-checking with tsrs (library, not a CLI)
//!
//! ## What this is
//!
//! Calls tsrs as a library: `tsrs_execute::execute::command_line(&ctx, sys,
//! ["--noEmit", "-p", tsconfig])` with a custom `tsrs_execute::tsc::System`
//! whose `diagnostic_sink` collects every diagnostic instead of printing text,
//! and a `tsrs_core::context::Context::background().with_cancel()` context -
//! the same entry the tsrs CLI uses, without spawning a process.
//!
//! Diagnostics are converted to structured records (`file`, `line`, `col`,
//! `code`, `category`, `source`, `message`; line and col are 1-based) and
//! written to `<dir>/diagnostics.json` through `Hosted::JSON`. `Check` returns
//! the whole report as a JSON value; `Fn` keeps the original
//! `Fn(&Path) -> Result<String, String>` signature for the Water CLI.
//!
//! ## What it refuses
//!
//! - A missing `tsconfig.json`: `Config_Missing`.
//! - Diagnostics / any non-Success exit: `Fn` returns the status, diagnostic
//!   count and `diagnostics.json` path as `Err`; the structured report is still
//!   written.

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

type Sink = Box<dyn Fn(P<Diagnostic>) + Send + Sync>;

/// A `tsrs_execute::tsc::System` that delegates to the OS system but collects
/// diagnostics through `diagnostic_sink` as structured JSON records.
struct Capturing {
	Inner:sys::OsSys,

	Collected:Arc<Mutex<Vec<serde_json::Value>>>,

	Sink:Sink,
}

impl Capturing {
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
/// `diagnostics.json`.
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

/// Type-checks `Dir/tsconfig.json` with tsrs (in-process).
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

#[cfg(test)]
mod Tests {
	use std::sync::atomic::{AtomicUsize, Ordering};

	use super::*;

	static Counter:AtomicUsize = AtomicUsize::new(0);

	// tsrs keeps process-wide state; run its checks one at a time.
	static Lock:Mutex<()> = Mutex::new(());

	fn Scratch(Name:&str) -> std::path::PathBuf {
		let Dir = std::env::temp_dir().join(format!(
			"WaterTypecheck-{}-{}-{}",
			std::process::id(),
			Name,
			Counter.fetch_add(1, Ordering::SeqCst)
		));

		let _ = std::fs::remove_dir_all(&Dir);

		std::fs::create_dir_all(&Dir).unwrap();

		Dir
	}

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

	#[test]
	fn Config_Missing() {
		let Root = Scratch("missing");

		assert!(
			matches!(Fn(&Root), Err(Error) if Error.starts_with("Config_Missing:"))
		);

		let _ = std::fs::remove_dir_all(&Root);
	}

	#[test]
	fn Diagnostics_Are_Written_As_Structured_Json() {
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
}
