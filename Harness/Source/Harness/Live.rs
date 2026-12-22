//! # Harness::Harness::Live: the live socket reader feeding the ledger
//!
//! ## Contract
//!
//! - `Start(WaterDir, Store) -> Result<Guard, String>`: on Unix binds the
//!   deterministic socket from `Socket(WaterDir)` before the server launches
//!   and spawns an accept loop; each connection reads newline-delimited
//!   `Events::Live` lines from a probe process, registers a session for `(pid,
//!   path)` on its first line, and appends every row to the durable
//!   `Events::Durable::Store`.
//! - `Socket(WaterDir) -> PathBuf`: a short deterministic socket path under the
//!   system temp dir so `sockaddr_un` stays below `SUN_LEN` on macOS.
//! - `Guard::Stop(&mut self)` and `Drop`: signal the reader tasks to stop,
//!   abort the accept loop and remove the socket file.
//! - Refuses a socket path that cannot be created or bound
//!   (`Events_Live_Bind_Failed: <message>`, mechanism: `Result`).
//! - `MUST NOT` fail the harness run on a malformed line or a failed append:
//!   decode and append errors are skipped, because the end-of-run CDP drain
//!   still supplies the rows and `Harness::Events::Merge` merges them into the
//!   same store.
//!
//! ## Limits
//!
//! - On non-Unix `Start` returns `Guard::Empty()` and reads nothing.
//! - Best-effort only: it never reports a per-line failure to the caller.
//! - A poisoned session map is recovered with `into_inner`; a poisoned store
//!   lock ends that connection's reader.

use std::{
	path::{Path, PathBuf},
	sync::{Arc, Mutex},
};

use bbtree::unsync::BBTreeMap;

use tokio::sync::watch;

/// The running reader; `Stop` ends it and removes the socket.
pub struct Guard {

	Sender:Option<watch::Sender<bool>>,

	Task:Option<tokio::task::JoinHandle<()>>,

	Socket:Option<PathBuf>,
}

impl Guard {

	/// A guard that owns no socket (non-unix or tests).
	pub fn Empty() -> Self { Self { Sender:None, Task:None, Socket:None } }

	/// Stops the reader and removes the socket file.
	pub fn Stop(&mut self) {
		if let Some(Sender) = self.Sender.take() {
			let _ = Sender.send(true);
		}

		if let Some(Task) = self.Task.take() {
			Task.abort();
		}

		if let Some(Socket) = self.Socket.take() {
			let _ = std::fs::remove_file(Socket);
		}
	}
}

impl Drop for Guard {

	fn drop(&mut self) { self.Stop(); }
}

/// The socket path for one harness run (short deterministic path under the
/// temp dir so `sockaddr_un` stays below `SUN_LEN` on macOS).
pub fn Socket(WaterDir:&Path) -> PathBuf {

	let Text = WaterDir.to_string_lossy();

	let mut Hash:u64 = 0xCBF29CE484222325;

	for Byte in Text.as_bytes() {
		Hash ^= *Byte as u64;

		Hash = Hash.wrapping_mul(0x100000001B3);
	}

	std::env::temp_dir().join(format!("water-ev-{:016x}.sock", Hash))
}

/// Starts the live socket reader feeding `Store`.
///
/// # Errors
///
/// Returns `Events_Live_Bind_Failed: <message>` when the socket directory or
/// socket cannot be created on Unix; on non-Unix it always returns
/// `Guard::Empty()`.
pub fn Start(
	WaterDir:&Path,

	Store:Arc<Mutex<::Events::Durable::Store>>,
) -> Result<Guard, String> {

	#[cfg(not(unix))]
	{
		let _ = (WaterDir, Store);

		Ok(Guard::Empty())
	}

	#[cfg(unix)]
	{
		Start_Unix(WaterDir, Store)
	}
}

#[cfg(unix)]
fn Start_Unix(
	WaterDir:&Path,

	Store:Arc<Mutex<::Events::Durable::Store>>,
) -> Result<Guard, String> {

	use tokio::{
		io::{AsyncBufReadExt, BufReader},
		net::UnixListener,
	};

	let Socket = Socket(WaterDir);

	if let Some(Parent) = Socket.parent() {
		std::fs::create_dir_all(Parent)
			.map_err(|Error| format!("Events_Live_Bind_Failed: {}", Error))?;
	}

	let _ = std::fs::remove_file(&Socket);

	let Listener = UnixListener::bind(&Socket)
		.map_err(|Error| format!("Events_Live_Bind_Failed: {}", Error))?;

	let (Sender, mut Receiver) = watch::channel(false);

	let Sessions:Arc<Mutex<BBTreeMap<(u32, String), u64>>> =
		Arc::new(Mutex::new(BBTreeMap::new()));

	let Task = tokio::spawn(async move {
		loop {
			tokio::select! {
				_ = Receiver.changed() => break,

				Accepted = Listener.accept() => {
					let Ok((Stream, _)) = Accepted else {
						break;
					};

					let Store = Store.clone();

					let Sessions = Sessions.clone();

					let mut Stop = Receiver.clone();

					tokio::spawn(async move {
						let Reader = BufReader::new(Stream);

						let mut Lines = Reader.lines();

						loop {
							tokio::select! {
								_ = Stop.changed() => break,

								Line = Lines.next_line() => {
									let Ok(Some(Text)) = Line else {
										break;
									};

									let Ok((PID, Meta, Row)) =
										::Events::Live::Decode(&Text)

									else {
										continue;
									};

									let Ok(mut Ledger) = Store.lock() else {
										break;
									};

									let Key = (PID, Meta.Path.clone());

									let Session = {
										let mut Known =
											Sessions.lock().unwrap_or_else(|E| {
												E.into_inner()
											});

										match Known.get(&Key).copied() {
											Some(ID) => ID,

											None => match Ledger.Register(&Meta) {
												Ok(ID) => {
													Known.insert(Key, ID);

													ID
												},

												Err(_) => continue,
											},
										}
									};

									let _ = Ledger.Append(Session, &[Row]);
								},
							}
						}
					});
				},
			}
		}
	});

	Ok(Guard { Sender:Some(Sender), Task:Some(Task), Socket:Some(Socket) })
}
