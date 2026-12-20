//! # Events::Durable: the durable event ledger (bbtree tables + journal)
//!
//! ## Contract
//!
//! - `Meta` holds session metadata (`Revision`, `Parser`, `Path`) with
//!   `To_Value`/`From_Value` wire conversion; `Event` holds one row with its
//!   `Session`, `Seq` and `Row`.
//! - `Env() -> Option<PathBuf>` returns `WATER_EVENTS_STORE` when set and
//!   non-empty; `Path(WaterDir) -> PathBuf` returns `Env()` or
//!   `<WaterDir>/Harness/Events.redb`.
//! - `Store::Open(Path) -> Result<Self, String>` creates parent directories,
//!   opens the append-only journal and replays existing lines into the `Events`
//!   (`(Session, Seq)` -> row bytes), `Sessions` (`u64` -> `Meta`), `Cursors`
//!   (`u64` -> next sequence) and `NextSeq` tables, ignoring malformed or
//!   truncated lines.
//! - `Store::Register(&Meta) -> Result<u64, String>` allocates a 1-based
//!   increasing session id and appends one `session` journal line.
//! - `Store::Append(Session, Rows) -> Result<Vec<u64>, String>` commits a batch
//!   in one journal write and returns the assigned sequence numbers;
//!   `Rows_Since`, `Take_Since`, `Cursor`, `Set_Cursor`, `Drain`, `Count`,
//!   `Count_All`, `Sessions`, `Export`, `Export_After`, `Last_Seq`, `Last`,
//!   `Location` and `Sync` read or persist ledger state.
//! - `MUST` sync the journal before mutating the in-memory tables; a failed
//!   write truncates the journal back to its previous length.
//! - `MUST` keep replay tolerant of a crash-torn tail line.
//! - Refuses `Append` for an unregistered session (`Session_Unknown`) and a row
//!   that does not decode (`Row_Decode_Failed`) (mechanism: `Result`).
//! - Refuses journal directory, read, open, metadata, write or sync failures
//!   with `Events_*` error text (mechanism: `Result`).
//! - Refuses `Meta::From_Value` when `revision` or `parser` is missing
//!   (`Session_Revision_Missing`, `Session_Parser_Missing`) (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - The `.redb` file is a JSON-lines journal, not a redb database.
//! - `Replay` silently ignores malformed lines and does not report them.
//! - `Set_Cursor` and `Drain` do not validate that the session was registered.

use std::{
	fs::{self, OpenOptions},
	io::Write,
	path::{Path as FsPath, PathBuf},
};

use bbtree::unsync::BBTreeMap;

/// Session metadata stored in the `sessions` table and the journal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Meta {

	/// Revision of the parser/probe that produced the rows.
	pub Revision:String,

	/// Parser identity (`probe`, `drain`, ...).
	pub Parser:String,

	/// Source path (target URL, `pid:<n>`, probe path, ...).
	pub Path:String,
}

impl Meta {

	/// Wire object for session metadata.
	pub fn To_Value(&self) -> serde_json::Value {
		serde_json::json!({
			"parser": self.Parser,
			"path": self.Path,
			"revision": self.Revision
		})
	}

	/// Parses session metadata from its wire object.
	pub fn From_Value(Value:&serde_json::Value) -> Result<Self, String> {
		let Revision = Value
			.get("revision")
			.and_then(|Item| Item.as_str())
			.ok_or_else(|| "Session_Revision_Missing".to_string())?
			.to_string();

		let Parser = Value
			.get("parser")
			.and_then(|Item| Item.as_str())
			.ok_or_else(|| "Session_Parser_Missing".to_string())?
			.to_string();

		let Path = Value
			.get("path")
			.and_then(|Item| Item.as_str())
			.unwrap_or("")
			.to_string();

		Ok(Self { Parser, Path, Revision })
	}
}

/// One durable event row with its ledger address.
#[derive(Clone, Debug)]
pub struct Event {

	/// Session id.
	pub Session:u64,

	/// Sequence within the session (0-based, dense).
	pub Seq:u64,

	/// The row payload.
	pub Row:crate::Row::Struct,
}

/// The durable event store: bbtree tables over an append-only journal.
pub struct Store {

	/// Journal file path.
	Path:PathBuf,

	/// Append handle on the journal.
	File:fs::File,

	/// `events` table: `(session, seq)` -> row JSON bytes.
	Events:BBTreeMap<(u64, u64), Vec<u8>>,

	/// `sessions` table: session id -> metadata.
	Sessions:BBTreeMap<u64, Meta>,

	/// `cursors` table: session id -> next sequence to drain.
	Cursors:BBTreeMap<u64, u64>,

	/// Next session id to allocate (1-based).
	NextSession:u64,

	/// Next sequence per session, derived from `Events`.
	NextSeq:BBTreeMap<u64, u64>,
}

/// Resolves the store path from `WATER_EVENTS_STORE`, else `None`.
pub fn Env() -> Option<PathBuf> {

	std::env::var("WATER_EVENTS_STORE")
		.ok()
		.map(|Value| Value.trim().to_string())
		.filter(|Value| !Value.is_empty())
		.map(PathBuf::from)
}

/// Resolves the durable store path: `WATER_EVENTS_STORE` when set, otherwise
/// `<WaterDir>/Harness/Events.redb`.
pub fn Path(WaterDir:&FsPath) -> PathBuf {

	Env().unwrap_or_else(|| WaterDir.join("Harness").join("Events.redb"))
}

impl Store {

	/// Opens or creates the ledger at `Path`, replaying any journal lines.
	pub fn Open(Path:&FsPath) -> Result<Self, String> {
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

		let File =
			OpenOptions::new().create(true).append(true).open(Path).map_err(
				|Error| format!("Events_Store_Open_Failed: {}", Error),
			)?;

		let mut Store = Self {
			File,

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

	/// The journal path this store owns.
	pub fn Location(&self) -> &FsPath { &self.Path }

	/// Replays journal lines into the tables; malformed/truncated lines are
	/// ignored so a crash-torn tail does not block reopening.
	fn Replay(&mut self, Text:&str) {
		for Line in Text.lines() {
			let Line = Line.trim();

			if Line.is_empty() {
				continue;
			}

			let Ok(Value) = serde_json::from_str::<serde_json::Value>(Line)

			else {
				continue;
			};

			match Value.get("op").and_then(|Item| Item.as_str()) {
				Some("session") => {
					let Some(Id) =
						Value.get("id").and_then(|Item| Item.as_u64())

					else {
						continue;
					};

					let Ok(Meta) = Meta::From_Value(&Value) else {
						continue;
					};

					if Id >= self.NextSession {
						self.NextSession = Id + 1;
					}

					self.Sessions.insert(Id, Meta);
				},

				Some("event") => {
					let Some(Session) =
						Value.get("session").and_then(|Item| Item.as_u64())

					else {
						continue;
					};

					let Some(Seq) =
						Value.get("seq").and_then(|Item| Item.as_u64())

					else {
						continue;
					};

					let Some(Row_Value) = Value.get("row") else {
						continue;
					};

					let Ok(Row) = crate::Row::Struct::From_Value(Row_Value)

					else {
						continue;
					};

					self.Events
						.insert((Session, Seq), Row.To_JSON().into_bytes());

					let Next = Seq + 1;

					let Entry =
						self.NextSeq.get(&Session).copied().unwrap_or(0);

					if Next > Entry {
						self.NextSeq.insert(Session, Next);
					}
				},

				Some("cursor") => {
					let Some(Session) =
						Value.get("session").and_then(|Item| Item.as_u64())

					else {
						continue;
					};

					let Some(Cursor) =
						Value.get("cursor").and_then(|Item| Item.as_u64())

					else {
						continue;
					};

					self.Cursors.insert(Session, Cursor);
				},

				_ => {},
			}
		}
	}

	/// Appends journal text and syncs it; truncates the file back on failure.
	fn Commit(&mut self, Text:&str) -> Result<(), String> {
		let Start = self
			.File
			.metadata()
			.map_err(|Error| {
				format!("Events_Journal_Metadata_Failed: {}", Error)
			})?
			.len();

		let Outcome = self
			.File
			.write_all(Text.as_bytes())
			.and_then(|_| self.File.sync_data());

		if let Err(Error) = Outcome {
			let _ = self.File.set_len(Start);

			return Err(format!("Events_Journal_Write_Failed: {}", Error));
		}

		Ok(())
	}

	/// Registers a session and returns its id (1-based, increasing).
	pub fn Register(&mut self, Meta:&Meta) -> Result<u64, String> {
		let Id = self.NextSession;

		let Line = serde_json::json!({
			"id": Id,
			"op": "session",
			"parser": Meta.Parser,
			"path": Meta.Path,
			"revision": Meta.Revision
		});

		let Text = format!(
			"{}\n",

			serde_json::to_string(&Line)
				.map_err(|Error| format!("Events_Encode_Failed: {}", Error))?
		);

		self.Commit(&Text)?;

		self.Sessions.insert(Id, Meta.clone());

		self.NextSession = Id + 1;

		Ok(Id)
	}

	/// Appends a batch of rows to `Session` in one journal write; returns the
	/// sequence numbers assigned to the rows.
	pub fn Append(
		&mut self,

		Session:u64,

		Rows:&[crate::Row::Struct],
	) -> Result<Vec<u64>, String> {
		if !self.Sessions.contains_key(&Session) {
			return Err("Session_Unknown".into());
		}

		if Rows.is_empty() {
			return Ok(Vec::new());
		}

		let mut Seq = self.NextSeq.get(&Session).copied().unwrap_or(0);

		let mut Lines = String::new();

		let mut Seqs = Vec::with_capacity(Rows.len());

		let mut Encoded:Vec<(u64, String)> = Vec::with_capacity(Rows.len());

		for Row in Rows {
			let Text = Row.To_JSON();

			let Line = serde_json::json!({
				"op": "event",
				"row": Row.To_Value(),
				"seq": Seq,
				"session": Session
			});

			Lines.push_str(
				&serde_json::to_string(&Line).map_err(|Error| {
					format!("Events_Encode_Failed: {}", Error)
				})?,
			);

			Lines.push('\n');

			Seqs.push(Seq);

			Encoded.push((Seq, Text));

			Seq += 1;
		}

		self.Commit(&Lines)?;

		for (RowSeq, Text) in Encoded {
			self.Events.insert((Session, RowSeq), Text.into_bytes());
		}

		self.NextSeq.insert(Session, Seq);

		Ok(Seqs)
	}

	/// Reads rows for `Session` with `Seq >= Cursor`, in sequence order.
	pub fn Rows_Since(
		&self,

		Session:u64,

		Cursor:u64,
	) -> Result<Vec<crate::Row::Struct>, String> {
		let mut Out:Vec<crate::Row::Struct> = Vec::new();

		for (_, Bytes) in
			self.Events.range((Session, Cursor)..=(Session, u64::MAX))

		{
			let Text = String::from_utf8_lossy(Bytes.as_slice());

			let Row = crate::Row::Struct::From_JSON(&Text)
				.map_err(|Error| format!("Row_Decode_Failed: {}", Error))?;

			Out.push(Row);
		}

		Ok(Out)
	}

	/// Reads rows since `Cursor` and returns `(rows, next_cursor)` without
	/// mutating the stored cursor.
	pub fn Take_Since(
		&self,

		Session:u64,

		Cursor:u64,
	) -> Result<(Vec<crate::Row::Struct>, u64), String> {
		let Rows = self.Rows_Since(Session, Cursor)?;

		let Next = self
			.Last_Seq(Session)
			.map(|Seq| Seq + 1)
			.unwrap_or(Cursor)
			.max(Cursor);

		Ok((Rows, Next))
	}

	/// The highest sequence stored for `Session`, if any.
	pub fn Last_Seq(&self, Session:u64) -> Option<u64> {
		self.Events
			.range((Session, 0)..=(Session, u64::MAX))
			.next_back()
			.map(|(Key, _)| Key.1)
	}

	/// The stored cursor for `Session` (0 when never advanced).
	pub fn Cursor(&self, Session:u64) -> u64 {
		self.Cursors.get(&Session).copied().unwrap_or(0)
	}

	/// Persists the cursor for `Session` in the journal.
	pub fn Set_Cursor(
		&mut self,

		Session:u64,

		Cursor:u64,
	) -> Result<(), String> {
		let Line = serde_json::json!({
			"cursor": Cursor,
			"op": "cursor",
			"session": Session
		});

		let Text = format!(
			"{}\n",

			serde_json::to_string(&Line)
				.map_err(|Error| format!("Events_Encode_Failed: {}", Error))?
		);

		self.Commit(&Text)?;

		self.Cursors.insert(Session, Cursor);

		Ok(())
	}

	/// Drains rows for `Session` since its stored cursor, advancing and
	/// persisting the cursor.
	pub fn Drain(
		&mut self,

		Session:u64,
	) -> Result<Vec<crate::Row::Struct>, String> {
		let Cursor = self.Cursor(Session);

		let (Rows, Next) = self.Take_Since(Session, Cursor)?;

		if Next != Cursor {
			self.Set_Cursor(Session, Next)?;
		}

		Ok(Rows)
	}

	/// Number of rows stored for `Session`.
	pub fn Count(&self, Session:u64) -> usize {
		self.Events.range((Session, 0)..=(Session, u64::MAX)).count()
	}

	/// Number of rows stored across every session.
	pub fn Count_All(&self) -> usize { self.Events.len() }

	/// Session metadata in session-id order.
	pub fn Sessions(&self) -> Vec<(u64, Meta)> {
		self.Sessions.iter().map(|(Id, Meta)| (*Id, Meta.clone())).collect()
	}

	/// All events in deterministic `(session, seq)` order.
	pub fn Export(&self) -> Result<Vec<Event>, String> {
		self.Export_After(None)
	}

	/// Events strictly after `Mark` in deterministic `(session, seq)` order.
	pub fn Export_After(
		&self,

		Mark:Option<(u64, u64)>,
	) -> Result<Vec<Event>, String> {
		let mut Out:Vec<Event> = Vec::new();

		for (Key, Bytes) in self.Events.iter() {
			if let Some(Mark) = Mark {
				if *Key <= Mark {
					continue;
				}
			}

			let Text = String::from_utf8_lossy(Bytes.as_slice());

			let Row = crate::Row::Struct::From_JSON(&Text)
				.map_err(|Error| format!("Row_Decode_Failed: {}", Error))?;

			Out.push(Event { Row, Seq:Key.1, Session:Key.0 });
		}

		Ok(Out)
	}

	/// The last event key, used as a baseline mark before a run.
	pub fn Last(&self) -> Option<(u64, u64)> {
		self.Events.iter().next_back().map(|(Key, _)| *Key)
	}

	/// Flushes the journal to disk.
	pub fn Sync(&mut self) -> Result<(), String> {
		self.File
			.sync_data()
			.map_err(|Error| format!("Events_Journal_Sync_Failed: {}", Error))
	}
}
