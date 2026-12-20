//! # Addon::Ledger: the process's durable store handle
//!
//! ## Contract
//!
//! - `Open_From_Env() -> Result<(), String>`: opens the store named by
//!   `Events::Durable::Env()` when set, otherwise leaves the runtime unopened.
//! - `Open(Path:&str) -> Result<(), String>`: trims `Path`; an empty path
//!   returns `Ok` without opening, the same path is a no-op, and any other path
//!   opens the store and registers a `probe` session (`Path` `pid:<pid>`,
//!   `Revision` `"1"`), replacing any prior store.
//! - `Record(Row:Events::Row::Struct) -> Result<(), String>`: appends one row
//!   to the open store; no-op when no store is open.
//! - `Drain() -> Result<Option<Vec<Events::Row::Struct>>, String>`: drains rows
//!   since the session cursor when a store is open, otherwise returns
//!   `Ok(None)`.
//! - `Flush() -> Result<(), String>`: syncs the open journal; no-op when no
//!   store is open.
//! - `MUST` serialize access through one process-wide `Mutex` initialized once
//!   by `OnceLock`.
//! - Refuses a poisoned mutex as `Err("Ledger_Poisoned")` (mechanism: `Result`
//!   from `Mutex::lock`).
//! - Refuses store open, register, append, drain, or sync failures by
//!   propagating the `Events::Durable` error string (mechanism: `Result` and
//!   `?`).
//!
//! ## Limits
//!
//! - Does not create a store when `WATER_EVENTS_STORE` is unset or empty;
//!   callers then fall back to the in-memory ring.
//! - Does not close or remove the previous store when `Open` switches to a
//!   different path.
//! - Does not validate `Row` contents or recover from a poisoned mutex.

use std::sync::{Mutex, MutexGuard, OnceLock};

use Events::Durable::{Meta, Store};

/// Process-wide durable store state.
struct Runtime {

	/// Open store, when one is configured.
	Store:Option<Store>,

	/// Registered session id for this process.
	Session:u64,

	/// Path of the open store.
	Path:String,
}

/// Process-wide runtime, initialized on first use.
static Runtime:OnceLock<Mutex<Runtime>> = OnceLock::new();

/// Locks the process-wide runtime, returning `Ledger_Poisoned` if the mutex is
/// poisoned.
fn Lock() -> Result<MutexGuard<'static, Runtime>, String> {

	Runtime
		.get_or_init(|| {
			Mutex::new(Runtime { Path:String::new(), Session:0, Store:None })
		})
		.lock()
		.map_err(|_| "Ledger_Poisoned".to_string())
}

/// Opens the store from `WATER_EVENTS_STORE` when set and non-empty.
pub fn Open_From_Env() -> Result<(), String> {

	match Events::Durable::Env() {
		Some(Path) => Open(&Path.to_string_lossy()),

		None => Ok(()),
	}
}

/// Opens the durable store at `Path` and registers this process's session; an
/// empty path or the already-open path is a no-op.
pub fn Open(Path:&str) -> Result<(), String> {

	let Path = Path.trim();

	if Path.is_empty() {
		return Ok(());
	}

	let mut Guard = Lock()?;

	if let Some(Store) = Guard.Store.as_ref() {
		let _ = Store;

		if Guard.Path == Path {
			return Ok(());
		}
	}

	let mut Store = Store::Open(std::path::Path::new(Path))?;

	let Meta = Meta {
		Parser:"probe".to_string(),

		Path:format!("pid:{}", std::process::id()),

		Revision:"1".to_string(),
	};

	let Session = Store.Register(&Meta)?;

	Guard.Store = Some(Store);

	Guard.Session = Session;

	Guard.Path = Path.to_string();

	Ok(())
}

/// Appends one row to the durable store when one is open.
pub fn Record(Row:Events::Row::Struct) -> Result<(), String> {

	let mut Guard = Lock()?;

	let Session = Guard.Session;

	if let Some(Store) = Guard.Store.as_mut() {
		Store.Append(Session, &[Row])?;
	}

	Ok(())
}

/// Drains rows since the session cursor when a store is open; `None` means
/// no store is open and the caller should use the in-memory ring.
pub fn Drain() -> Result<Option<Vec<Events::Row::Struct>>, String> {

	let mut Guard = Lock()?;

	let Session = Guard.Session;

	match Guard.Store.as_mut() {
		Some(Store) => Store.Drain(Session).map(Some),

		None => Ok(None),
	}
}

/// Syncs the journal when a store is open.
pub fn Flush() -> Result<(), String> {

	let mut Guard = Lock()?;

	if let Some(Store) = Guard.Store.as_mut() {
		Store.Sync()?;
	}

	Ok(())
}

#[cfg(test)]
mod Tests {
	fn Row(Port:&str) -> Events::Row::Struct {
		Events::Row::Struct {
			Args:String::new(),

			ArgsBytes:4,

			DurationMS:1,

			Error:false,

			Flow:"flow".to_string(),

			PID:std::process::id() as u64,

			Port:Port.to_string(),

			Result:String::new(),

			ResultBytes:8,

			Stack:vec!["A".to_string()],
		}
	}

	#[test]
	fn Record_Then_Drain_Roundtrips_Through_Durable_Store() {
		let Dir = tempfile::tempdir().unwrap();

		let File = Dir.path().join("Harness").join("Events.redb");

		super::Open(&File.to_string_lossy()).unwrap();

		super::Record(Row("Addon/A")).unwrap();

		super::Record(Row("Addon/B")).unwrap();

		super::Flush().unwrap();

		let First = super::Drain().unwrap().expect("store open");

		assert_eq!(First.len(), 2);

		assert_eq!(First[0].Port, "Addon/A");

		assert_eq!(First[1].Port, "Addon/B");

		let Second = super::Drain().unwrap().expect("store open");

		assert!(Second.is_empty());

		super::Record(Row("Addon/C")).unwrap();

		let Third = super::Drain().unwrap().expect("store open");

		assert_eq!(Third.len(), 1);

		assert_eq!(Third[0].Port, "Addon/C");

		let Reopened = Events::Durable::Store::Open(&File).unwrap();

		assert_eq!(Reopened.Count_All(), 3);

		assert_eq!(Reopened.Cursor(1), 3);
	}
}
