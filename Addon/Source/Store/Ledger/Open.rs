//! # Addon::Store::Ledger::Open: open the durable store
//!
//! ## Contract
//!
//! - `Fn(Path:&str) -> Result<(), String>`: trims `Path`; an empty path
//!   returns `Ok` without opening, the same path is a no-op, and any other
//!   path opens the store and registers a `probe` session (`Path`
//!   `pid:<pid>`, `Revision` `"1"`), replacing any prior store.
//! - Refuses a poisoned mutex (`Ledger_Poisoned`) and propagates the
//!   `Events::Ledger::Durable` open/register error string (mechanism:
//!   `Result` and `?`).
//!
//! ## Limits
//!
//! - Does not close or remove the previous store when switching to a different
//!   path.

/// Opens the durable store at `Path` and registers this process's session; an
/// empty path or the already-open path is a no-op.
pub fn Fn(Path:&str) -> Result<(), String> {
	let Path = Path.trim();

	if Path.is_empty() {
		return Ok(());
	}

	let mut Guard = super::Lock::Fn()?;

	if let Some(Store) = Guard.Store.as_ref() {
		let _ = Store;

		if Guard.Path == Path {
			return Ok(());
		}
	}

	let mut Store = Durable_Store::Open(std::path::Path::new(Path))?;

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

use Events::Ledger::Durable::Meta::Struct as Meta;
use Events::Ledger::Durable::Store::Struct as Durable_Store;
