//! # Harness::Harness::Ready: wait for the inspectors and resolve targets
//!
//! ## Contract
//!
//! - `Fn(Port, ExtPort, Process) -> Result<Vec<String>, String>`: polls the
//!   main inspector (`127.0.0.1:<Port>`) and, when supplied, the extension-host
//!   inspector (`127.0.0.1:<ExtPort>`) until each answers, checking the child
//!   for an early exit on every tick; returns the filtered debugger URLs with
//!   the main target first and the extension-host target second.
//! - `Address(Port) -> String`: the inspector address for `Port`.
//! - `Filter(Value) -> Vec<String>`: keeps targets whose `type` is absent or
//!   `node` and whose `webSocketDebuggerUrl` is non-empty, de-duplicated in
//!   response order.
//! - `Target(Address) -> Result<Vec<String>, String>`: fetches and filters
//!   `/json/list` from one inspector.
//! - Refuses a child that exited before the main inspector opened
//!   (`Server_Exited: <status>`), a main inspector that never opens within the
//!   30-second deadline (`Inspector_Timeout`), a child status read failure
//!   (`Child_Status_Failed`), a failed fetch (`connect:<message>`) and an empty
//!   target list (`No_Inspector_URL`) (mechanism: `Result`).
//!
//! ## Limits
//!
//! - If the extension-host inspector does not appear before the deadline, the
//!   main target is still returned and a note is printed to stderr.
//! - A failed `Target` fetch is not retried within a tick; the next poll
//!   retries it.

use std::{
	net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream},
	time::{Duration, Instant},
};

use serde_json::Value;

use super::Child;

/// How long the inspectors have to open after the spawn.
const Timeout:Duration = Duration::from_secs(30);

/// Delay between readiness polls.
const Poll:Duration = Duration::from_millis(250);

/// TCP connect probe budget per poll.
const Connect:Duration = Duration::from_millis(250);

/// HTTP timeout for one `/json/list` request.
const ListTimeout:Duration = Duration::from_secs(5);

/// The inspector address for `Port`.
pub fn Address(Port:u16) -> String {

	format!("{}:{}", super::Launch::Host, Port)
}

/// Keeps only `node` targets with a non-empty `webSocketDebuggerUrl`,
/// de-duplicated in response order.
pub fn Filter(Value:&Value) -> Vec<String> {

	let Some(Items) = Value.as_array() else {
		return Vec::new();
	};

	let mut Out:Vec<String> = Vec::new();

	for Item in Items {
		if let Some(Type) = Item.get("type").and_then(Value::as_str) {
			if !Type.is_empty() && Type != "node" {
				continue;
			}
		}

		let Some(URL) =
			Item.get("webSocketDebuggerUrl").and_then(Value::as_str)

		else {
			continue;
		};

		if URL.is_empty() || Out.iter().any(|Existing| Existing == URL) {
			continue;
		}

		Out.push(URL.to_string());
	}

	Out
}

/// Fetches and filters `/json/list` from one inspector `Address`.
///
/// # Errors
///
/// Returns `connect:<message>` when the request fails and `No_Inspector_URL`
/// when the body is not JSON or yields no debugger URL.
pub async fn Target(Address:&str) -> Result<Vec<String>, String> {

	let URL = format!("http://{}/json/list", Address);

	let Response = reqwest::Client::new()
		.get(&URL)
		.timeout(ListTimeout)
		.send()
		.await
		.map_err(|Error| format!("connect:{}", Error))?;

	let Value = Response
		.json::<Value>()
		.await
		.map_err(|_| "No_Inspector_URL".to_string())?;

	let Out = Filter(&Value);

	if Out.is_empty() {
		return Err("No_Inspector_URL".into());
	}

	Ok(Out)
}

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

	Process:&mut Child::Guard,
) -> Result<Vec<String>, String> {

	let MainAddress = Address(Port);

	let ExtAddress = ExtPort.map(Address);

	let Socket = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), Port);

	let Deadline = Instant::now() + Timeout;

	let mut Main:Option<Vec<String>> = None;

	let mut Ext:Option<Vec<String>> = None;

	loop {
		if let Some(Status) = Process.Try_Wait()? {
			return Err(format!("Server_Exited: {}", Status));
		}

		if Main.is_none()

			&& TcpStream::connect_timeout(&Socket, Connect).is_ok()

		{
			if let Ok(URLs) = Target(&MainAddress).await {
				if !URLs.is_empty() {
					Main = Some(URLs);
				}
			}
		}

		if let (Some(Address), None) = (&ExtAddress, &Ext) {
			if let Ok(URLs) = Target(Address).await {
				if !URLs.is_empty() {
					Ext = Some(URLs);
				}
			}
		}

		let Ready = Main.is_some() && (ExtAddress.is_none() || Ext.is_some());

		if Ready {
			break;
		}

		if Instant::now() >= Deadline {
			if Main.is_none() {
				return Err("Inspector_Timeout".into());
			}

			eprintln!("ext host target not found before deadline");

			break;
		}

		tokio::time::sleep(Poll).await;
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
