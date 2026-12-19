//! # WaterHarness::Harness::Ready: wait for the inspector and resolve it
//!
//! ## What this is
//!
//! Polls `127.0.0.1:<Port>` until the node inspector answers, checking the
//! child for an early exit on every tick, then resolves the target with
//! `WaterShock::Resolve::Fn` and returns the `ws://` debugger URL.
//!
//! ## What it refuses
//!
//! - A child that exited before the inspector opened: `Server_Exited:
//!   <status>`.
//! - An inspector that never opens within the deadline: `Inspector_Timeout`.
//! - A child status read failure: `Child_Status_Failed`.

use std::{
	net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream},
	time::{Duration, Instant},
};

use super::Child;

/// How long the inspector has to open after the spawn.
const Timeout:Duration = Duration::from_secs(30);

/// Delay between readiness polls.
const Poll:Duration = Duration::from_millis(250);

/// TCP connect probe budget per poll.
const Connect:Duration = Duration::from_millis(250);

/// The inspector address for `Port`.
pub fn Address(Port:u16) -> String {
	format!("{}:{}", super::Launch::Host, Port)
}

/// Waits for the inspector, returns its `ws://` debugger URL.
pub async fn Fn(Port:u16, Process:&mut Child::Guard) -> Result<String, String> {
	let Address = Address(Port);

	let Socket = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), Port);

	let Deadline = Instant::now() + Timeout;

	loop {
		if let Some(Status) = Process.Try_Wait()? {
			return Err(format!("Server_Exited: {}", Status));
		}

		if Instant::now() >= Deadline {
			return Err("Inspector_Timeout".into());
		}

		if TcpStream::connect_timeout(&Socket, Connect).is_ok() {
			if let Ok(URL) = WaterShock::Shock::Resolve::Fn(&Address).await {
				return Ok(URL);
			}
		}

		tokio::time::sleep(Poll).await;
	}
}
