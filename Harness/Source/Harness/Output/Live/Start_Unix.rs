//! # Harness::Harness::Output::Live::Start_Unix: Start Unix
//!
//! ## Contract
//!
//! - Leaf `Start_Unix` of `Harness::Harness::Output::Live`; the parent router contract applies.

pub(super) fn Fn(
	WaterDir:&Path,

	Store:Arc<Mutex<::Events::Ledger::Durable::Store::Struct>>,
) -> Result<Guard, String> {
	let Socket = Socket::Fn(WaterDir);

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
										::Events::Socket::Live::Decode::Fn(&Text)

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

	use tokio::{
		io::{AsyncBufReadExt, BufReader},
		net::UnixListener,
	};

	Ok(Guard { Sender:Some(Sender), Task:Some(Task), Socket:Some(Socket) })
}

use std::path::Path;
use std::sync::{Arc, Mutex};

use bbtree::unsync::BBTreeMap;
use tokio::sync::watch;

use super::Guard::Struct as Guard;
use super::Socket;
