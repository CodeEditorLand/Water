//! # Water::Shock: the probe from the outside (reverse)
//!
//! ## What this is
//!
//! Shock is Splash reversed: instead of a probe loaded inside the process, an
//! external client attaches to a running Node/V8 inspector (`--inspect`),
//! resolves `webSocketDebuggerUrl` from `/json/list`, performs the WebSocket
//! handshake and injects the same probe bootstrap into the target context via
//! `Runtime.evaluate`. No `.cjs`/`.ts` file is copied into the target; the
//! injection also sets `__WATER_PROBE_PATH__` so children spawned afterwards
//! load `probe.node` through `NODE_OPTIONS`.
//!
//! ## What it refuses
//!
//! - No inspector endpoint or no `webSocketDebuggerUrl`: `No_Inspector_Url`.
//! - A refused handshake or closed socket: returned as `Err`.
//! - An inspector `error` or evaluation exception: `Inspector_Error` /
//!   `Exception`.

use std::{
	io::{Read, Write},
	net::TcpStream,
	time::Duration,
};

fn Connect(Target:&str) -> Result<TcpStream, String> {
	let Url = Resolve(Target)?;
	let (Host, Port, Path) = Parse(&Url)?;
	let mut Stream = TcpStream::connect((Host.as_str(), Port))
		.map_err(|Error| format!("connect:{}", Error))?;
	let _ = Stream.set_read_timeout(Some(Duration::from_secs(10)));
	let _ = Stream.set_write_timeout(Some(Duration::from_secs(10)));
	Handshake(&mut Stream, &Host, Port, &Path)?;

	Ok(Stream)
}

fn Evaluate(Stream:&mut TcpStream, Id:u64, Expression:&str) -> Result<String, String> {
	let Request = serde_json::json!({
		"id": Id,
		"method": "Runtime.evaluate",
		"params": {
			"expression": Expression,
			"returnByValue": true,
			"awaitPromise": false
		}
	});

	SendText(Stream, &Request.to_string())?;

	for _ in 0..128 {
		let Text = ReadText(Stream)?;

		if let Ok(Value) = serde_json::from_str::<serde_json::Value>(&Text) {
			if Value.get("id").and_then(|Item| Item.as_u64()) == Some(Id) {
				if let Some(Error) = Value.get("error") {
					return Err(format!("Inspector_Error:{}", Error));
				}

				if let Some(Details) = Value.pointer("/result/exceptionDetails") {
					return Err(format!("Exception:{}", Details));
				}

				let Outcome = Value
					.pointer("/result/result/value")
					.and_then(|Item| Item.as_str())
					.unwrap_or("ok")
					.to_string();

				return Ok(Outcome);
			}
		}
	}

	Err("No_Response".into())
}

/// Attaches to `Target`, loads the addon (which installs the probe), returns
/// the evaluation outcome.
pub fn Fn(
	Target:&str,
	_WaterDir:&std::path::Path,
	ProbePath:&str,
) -> Result<String, String> {
	let mut Stream = Connect(Target)?;

	let Probe =
		serde_json::to_string(ProbePath).map_err(|Error| Error.to_string())?;
	// Loading the addon runs its `#[module_exports]` hook: it exposes
	// `record`/`drain`, sets the parameters and runs the probe bootstrap.
	let Expression = format!(
		"(typeof require === 'function' ? require({0}) : process.getBuiltinModule('module').createRequire(process.cwd() + '/__water__.js')({0})); 'installed'",
		Probe
	);

	let Outcome = Evaluate(&mut Stream, 1, &Expression)?;

	let Resume = serde_json::json!({ "id": 2, "method": "Runtime.runIfWaitingForDebugger" });
	let _ = SendText(&mut Stream, &Resume.to_string());

	Ok(Outcome)
}

/// Drains the in-memory events from `Target` (addon `drain()`), returns JSON.
pub fn Drain(Target:&str) -> Result<String, String> {
	let mut Stream = Connect(Target)?;
	let Expression = "(globalThis.__waterNative && globalThis.__waterNative.drain) ? globalThis.__waterNative.drain() : '[]'";

	Evaluate(&mut Stream, 1, Expression)
}

/// Drains the in-memory events from `Targets`, returns `(target, json)` pairs.
pub fn MultiDrain(Targets:&[String]) -> Result<Vec<(String, String)>, String> {
	let mut Out:Vec<(String, String)> = Vec::new();

	for Target in Targets.iter() {
		let Trimmed = Target.trim();

		if Trimmed.is_empty() {
			continue;
		}

		let Text = Drain(Trimmed)?;

		Out.push((Trimmed.to_string(), Text));
	}

	Ok(Out)
}

/// Attaches to `Targets` (one or more inspector/CDP endpoints), injects the
/// probe into each, returns `(target, outcome)` pairs.
pub fn Multi(Targets:&[String], WaterDir:&std::path::Path, ProbePath:&str) -> Result<Vec<(String, String)>,String> {
	let mut Out:Vec<(String, String)> = Vec::new();

	for Target in Targets.iter() {
		let Trimmed = Target.trim();

		if Trimmed.is_empty() {
			continue;
		}

		let Outcome = Fn(Trimmed, WaterDir, ProbePath)?;

		Out.push((Trimmed.to_string(), Outcome));
	}

	Ok(Out)
}

fn Resolve(Target:&str) -> Result<String,String> {
	if Target.starts_with("ws://") {
		return Ok(Target.to_string());
	}

	let Base = if Target.starts_with("http://") {
		Target.to_string()
	} else {
		format!("http://{}", Target)
	};
	let Rest = Base.trim_start_matches("http://");
	let (HostPort, Prefix) = match Rest.find('/') {
		Some(Index) => (&Rest[..Index], &Rest[Index..]),
		None => (Rest, ""),
	};
	let mut Stream = TcpStream::connect(HostPort)
		.map_err(|Error| format!("connect:{}", Error))?;
	let _ = Stream.set_read_timeout(Some(Duration::from_secs(10)));
	let Suffix = format!("{}/json/list", Prefix.trim_end_matches('/'));
	let Request = format!(
		"GET {} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n",
		Suffix, HostPort
	);

	Stream.write_all(Request.as_bytes()).map_err(|Error| Error.to_string())?;

	let mut Text = String::new();
	let _ = Stream.read_to_string(&mut Text);

	let Needle = "\"webSocketDebuggerUrl\"";
	let Some(Index) = Text.find(Needle) else {
		return Err("No_Inspector_Url".into());
	};
	let Rest = &Text[Index + Needle.len()..];
	let Some(Start) = Rest.find("ws://") else {
		return Err("No_Inspector_Url".into());
	};
	let Rest = &Rest[Start..];
	let Some(End) = Rest.find('"') else {
		return Err("No_Inspector_Url".into());
	};

	Ok(Rest[..End].to_string())
}

fn Parse(Url:&str) -> Result<(String, u16, String), String> {
	let Rest = Url.strip_prefix("ws://").ok_or("Bad_Url")?;
	let (HostPort, Path) = match Rest.find('/') {
		Some(Index) => (&Rest[..Index], &Rest[Index..]),
		None => (Rest, "/"),
	};
	let (Host, Port) = match HostPort.rsplit_once(':') {
		Some((Host, Port)) => {
			(Host.to_string(), Port.parse::<u16>().map_err(|_| "Bad_Port")?)
		},
		None => (HostPort.to_string(), 80u16),
	};

	Ok((Host, Port, Path.to_string()))
}

fn Handshake(
	Stream:&mut TcpStream,
	Host:&str,
	Port:u16,
	Path:&str,
) -> Result<(), String> {
	let Request = format!(
		"GET {} HTTP/1.1\r\nHost: {}:{}\r\nUpgrade: websocket\r\nConnection: \
		 Upgrade\r\nSec-WebSocket-Key: \
		 dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n\r\n",
		Path, Host, Port
	);

	Stream.write_all(Request.as_bytes()).map_err(|Error| Error.to_string())?;

	let mut Seen:Vec<u8> = Vec::new();
	let mut Byte = [0u8; 1];

	while !Seen.ends_with(b"\r\n\r\n") {
		match Stream.read(&mut Byte) {
			Ok(0) => return Err("Handshake_Closed".into()),
			Ok(_) => Seen.push(Byte[0]),
			Err(Error) => return Err(format!("Handshake:{}", Error)),
		}

		if Seen.len() > 8192 {
			return Err("Handshake_Too_Large".into());
		}
	}

	let Text = String::from_utf8_lossy(&Seen);

	if !Text.starts_with("HTTP/1.1 101") && !Text.starts_with("HTTP/1.0 101") {
		return Err(format!(
			"Handshake_Refused:{}",
			Text.lines().next().unwrap_or("")
		));
	}

	Ok(())
}

fn SendText(Stream:&mut TcpStream, Text:&str) -> Result<(), String> {
	SendFrame(Stream, 0x81, Text.as_bytes())
}

fn SendPong(Stream:&mut TcpStream, Payload:&[u8]) -> Result<(), String> {
	SendFrame(Stream, 0x8A, Payload)
}

fn SendFrame(
	Stream:&mut TcpStream,
	First:u8,
	Payload:&[u8],
) -> Result<(), String> {
	let Mask = [0x12u8, 0x34, 0x56, 0x78];
	let mut Frame:Vec<u8> = Vec::new();
	Frame.push(First);

	if Payload.len() < 126 {
		Frame.push(0x80 | Payload.len() as u8);
	} else if Payload.len() <= 65535 {
		Frame.push(0x80 | 126);
		Frame.extend_from_slice(&(Payload.len() as u16).to_be_bytes());
	} else {
		Frame.push(0x80 | 127);
		Frame.extend_from_slice(&(Payload.len() as u64).to_be_bytes());
	}

	Frame.extend_from_slice(&Mask);

	for (Index, Byte) in Payload.iter().enumerate() {
		Frame.push(Byte ^ Mask[Index % 4]);
	}

	Stream.write_all(&Frame).map_err(|Error| Error.to_string())
}

fn ReadText(Stream:&mut TcpStream) -> Result<String, String> {
	loop {
		let mut Head = [0u8; 2];
		Stream.read_exact(&mut Head).map_err(|Error| Error.to_string())?;

		let Opcode = Head[0] & 0x0F;
		let Masked = Head[1] & 0x80 != 0;
		let mut Length = (Head[1] & 0x7F) as usize;

		if Length == 126 {
			let mut Bytes = [0u8; 2];
			Stream.read_exact(&mut Bytes).map_err(|Error| Error.to_string())?;
			Length = u16::from_be_bytes(Bytes) as usize;
		} else if Length == 127 {
			let mut Bytes = [0u8; 8];
			Stream.read_exact(&mut Bytes).map_err(|Error| Error.to_string())?;
			Length = u64::from_be_bytes(Bytes) as usize;
		}

		let mut Mask = [0u8; 4];

		if Masked {
			Stream.read_exact(&mut Mask).map_err(|Error| Error.to_string())?;
		}

		let mut Payload = vec![0u8; Length];
		Stream.read_exact(&mut Payload).map_err(|Error| Error.to_string())?;

		if Masked {
			for (Index, Byte) in Payload.iter_mut().enumerate() {
				*Byte ^= Mask[Index % 4];
			}
		}

		match Opcode {
			0x1 => return Ok(String::from_utf8_lossy(&Payload).to_string()),

			0x8 => return Err("Closed".into()),

			0x9 => {
				SendPong(Stream, &Payload)?;
				continue;
			},

			_ => continue,
		}
	}
}
