//! # Events::Ledger::Durable::Store::Lifecycle::Open: open or create the ledger
//!
//! ## Contract
//!
//! - `Struct::Open(Path) -> Result<Self, String>`: creates parent directories,
//!   opens the append-only journal and replays existing lines into the
//!   `Events`, `Sessions`, `Cursors` and `NextSeq` tables, ignoring malformed
//!   or truncated lines.
//! - Refuses journal directory, read or open failures with `Events_*` error
//!   text (mechanism: `Result`).
//!
//! ## Limits
//!
//! - The `.redb` file is a JSON-lines journal, not a redb database.

impl Struct {

	/// Opens or creates the ledger at `Path`, replaying any journal lines.
	pub fn Open(Path:&FSPath) -> Result<Self, String> {
		if let Some(Parent) = Path.parent() {
			if !Parent.as_os_str().is_empty() {
				fs::create_dir_all(Parent).map_err(|Error| {
					format!("Events_Store_Directory_Failed: {}", Error)
				})?;
			}
		}

		let Existing = if Path.exists() {
			fs::read_to_string(Path).map_err(|Error| {
				format!("Events_Store_Read_Failed: {}", Error)
			})?
		} else {
			String::new()
		};

		let mut Store = Self {
			File:OpenOptions::new()
				.create(true)
				.append(true)
				.open(Path)
				.map_err(|Error| {
					format!("Events_Store_Open_Failed: {}", Error)
				})?,

			Path:Path.to_path_buf(),

			Events:BBTreeMap::new(),

			Sessions:BBTreeMap::new(),

			Cursors:BBTreeMap::new(),

			NextSession:1,

			NextSeq:BBTreeMap::new(),
		};

		Store.Replay(&Existing);

		Ok(Store)
	}
}

use std::{
	fs::{self, OpenOptions},
	path::Path as FSPath,
};

use bbtree::unsync::BBTreeMap;

use crate::Ledger::Durable::Store::Struct;
