//! # Harness::Harness::Stage::Ready::Inspector::Fn: Fn
//!
//! ## Contract
//!
//! - Leaf `Fn` of `Harness::Harness::Stage::Ready::Inspector`; the parent
//!   router contract applies.

/// Waits for the main inspector and optionally the extension-host inspector,
/// returns their `ws://` debugger URLs (main first).
///
/// # Errors
///
/// Returns `Server_Exited: <status>` when the child exits,
/// `Child_Status_Failed` when the child status cannot be read, and
/// `Inspector_Timeout` when the main inspector never answers before the
/// deadline.
pub async fn Fn(
	Port:u16,

	ExtPort:Option<u16>,

	Process:&mut Child::Guard::Struct,
) -> Result<Vec<String>, String> {

	let MainAddress = Address::Fn(Port);

	let ExtAddress = ExtPort.map(Address::Fn);

	let Socket = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), Port);

	let Deadline = Instant::now() + Timeout::Const;

	let mut Main:Option<Vec<String>> = None;

	let mut Ext:Option<Vec<String>> = None;

	loop {
		if let Some(Status) = Process.Try_Wait()? {
			return Err(format!("Server_Exited: {}", Status));
		}

		if Main.is_none()

			&& TcpStream::connect_timeout(&Socket, Connect::Const).is_ok()

		{
			if let Ok(URLs) = Target::Fn(&MainAddress).await {
				if !URLs.is_empty() {
					Main = Some(URLs);
				}
			}
		}

		if let (Some(Address), None) = (&ExtAddress, &Ext) {
			if let Ok(URLs) = Target::Fn(Address).await {
				if !URLs.is_empty() {
					Ext = Some(URLs);
				}
			}
		}

		if Main.is_some() && (ExtAddress.is_none() || Ext.is_some()) {
			break;
		}

		if Instant::now() >= Deadline {
			if Main.is_none() {
				return Err("Inspector_Timeout".into());
			}

			Hosted::BestEffort_Stderr!(
				"ext host target not found before deadline"
			);

			break;
		}

		tokio::time::sleep(Poll::Const).await;
	}

	let mut Out = Main.unwrap_or_default();

	if let Some(URLs) = Ext {
		for URL in URLs {
			if !Out.contains(&URL) {
				Out.push(URL);
			}
		}
	}

	Ok(Out)
}

use std::{
	net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream},
	time::Instant,
};

use crate::Harness::Child;

use super::{
	super::Contract::{Connect, Poll, Timeout},
	Address,
	Target,
};
