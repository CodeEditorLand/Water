//! # Policy::RouteRecord: build-organization route and variant coverage rows
//!
//! ## Contract
//!
//! - `Rows() -> Vec<Row>` enumerates every named route `R1`-`R43`, the full
//!   `Shell(4) x Workbench(6) x ExtensionHost(5) x Transport(9)` combination
//!   grid (all `1080` rows; `120` valid and `960` invalid with the exact
//!   `Invalid_Route: <Field>=<value>: <reason>` invariant refusal), every
//!   Mountain `Route.rs` profile (`39`) and every `.env.Land.*` overlay (`13`).
//!   Rows are sorted by `ID` and no configuration is discarded.
//! - `Policy_Rows() -> Vec<Policy_Row>` projects every record row into a Policy
//!   route row with `Strategy`, `Reason`, `Witness`, `Evidence` and a
//!   deterministic SHA-256 `Digest`.
//! - `Document() -> Value` renders `Routes.json` with `schema`, `basis`,
//!   `dimensions`, `invariants`, `counts`, `rows` and the `routes` alias.
//! - `Invariants() -> &'static [&'static str]` returns the invariant rule texts
//!   used by the combination validator and emitted route table.
//! - `MUST` keep the spec tables aligned with
//!   `Mountain/Configuration/Source/Route.rs` (`PRESETS` 23, `PROFILES` 39,
//!   `OVERLAYS` 13) and the notes (`R1`-`R43`, `120` valid combinations).
//! - Refuses nothing at this level: pure deterministic data (mechanism:
//!   explicit spec tables).
//!
//! ## Limits
//!
//! - The four core dimensions are the Variants note's six Workbench and five
//!   ExtensionHost spellings; finer values (`Embedded`, `RemoteWeb`,
//!   `CocoonInProcess`, `WebWorker`) appear in the named `R1`-`R43` rows and
//!   profiles/overlays so they are preserved without changing the `120` valid
//!   combination count.
//! - Does not read `Mountain/Configuration/Source/Route.rs` or the notes at
//!   runtime; the explicit tables mirror them and are pinned by tests.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// Core shell dimension values (Variants §8).
pub const SHELLS:[&str; 4] = ["Tauri", "Browser", "Node", "Electron"];

/// Core workbench dimension values (Variants §8).
pub const WORKBENCHES:[&str; 6] =
	["Server", "Static", "Bundled", "Sky", "Desktop", "None"];

/// Core extension-host dimension values (Variants §8).
pub const EXTENSION_HOSTS:[&str; 5] =
	["ServerNode", "CocoonNode", "GroveWASM", "WebWorker", "None"];

/// Core transport dimension values (Variants §8, plus Vine gRPC and gRPC-web).
pub const TRANSPORTS:[&str; 9] = [
	"ServerWS",
	"TauriIPC",
	"TauriChannel",
	"TauriEvents",
	"WebSocketDirect",
	"VineGRPC",
	"VineGRPCWeb",
	"ElectronIPC",
	"None",
];

/// Invariant rule texts validated for every combination and emitted into the
/// product route table.
pub const INVARIANTS:[&str; 6] = [
	"Workbench=Server requires ExtensionHost=ServerNode, Transport=ServerWS, \
	 Compile=Server and Shell=Tauri, Browser or Node",
	"Workbench=Desktop requires Shell=Electron, Transport=ElectronIPC, \
	 ExtensionHost=ServerNode, CocoonNode or None and Compile=Desktop",
	"Workbench=None requires Shell=Node, ExtensionHost=CocoonNode, \
	 ExtensionHostWorker, GroveWASM or None and Transport=WebSocketDirect or \
	 None",
	"Workbench=Static, Bundled or Sky requires ExtensionHost not ServerNode; \
	 Shell=Electron is invalid",
	"Shell=Tauri requires Transport=TauriIPC, TauriChannel, TauriEvents, \
	 VineGRPC or VineGRPCWeb; TauriEvents requires Workbench=Sky",
	"Shell=Browser with Workbench=Static, Bundled or Sky requires \
	 Transport=WebSocketDirect, VineGRPCWeb or None; Shell=Node requires \
	 Transport=WebSocketDirect or None; ExtensionHost=CocoonNode requires \
	 WebSocketDirect when Transport=None",
];

/// One route/variant coverage record row.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Row {
	/// Stable row identifier (`R1`-`R43`, `Combination/...`, `Profile/...`,
	/// `Overlay/...`).
	pub ID:String,

	/// Row kind (`Route`, `Combination`, `Profile` or `Overlay`).
	pub Kind:String,

	/// Route/preset name.
	pub Route:String,

	/// Shell dimension value.
	pub Shell:String,

	/// Workbench dimension value.
	pub Workbench:String,

	/// Extension-host dimension value.
	pub ExtensionHost:String,

	/// Transport dimension value.
	pub Transport:String,

	/// Compile flavours (comma separated).
	pub Compile:String,

	/// `Valid`, `Invalid` or `Gate`.
	pub Status:String,

	/// Human-readable reason or exact invariant refusal.
	pub Reason:String,

	/// Evidence source (note section, Mountain table or verification).
	pub Evidence:String,
}

/// One `Policy.json` route/variant row.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Policy_Row {
	/// Stable row identifier.
	pub ID:String,

	/// Row kind.
	pub Kind:String,

	/// Route/preset name.
	pub Route:String,

	/// Shell dimension value.
	pub Shell:String,

	/// Workbench dimension value.
	pub Workbench:String,

	/// Extension-host dimension value.
	pub ExtensionHost:String,

	/// Transport dimension value.
	pub Transport:String,

	/// Compile flavours (comma separated).
	pub Compile:String,

	/// `Valid`, `Invalid` or `Gate`.
	pub Status:String,

	/// Policy strategy (`Fuzz` for valid rows, `Skip` for gated/invalid rows).
	pub Strategy:String,

	/// Reason or exact invariant refusal.
	pub Reason:String,

	/// Deterministic witness labels.
	pub Witness:Vec<String>,

	/// Evidence source.
	pub Evidence:String,

	/// SHA-256 digest of this row excluding `Digest`.
	pub Digest:String,
}

/// Named Mountain route presets, sorted by name (mirrors `Route.rs` `PRESETS`).
pub const PRESETS:[(&str, &str, &str, &str, &str, &str); 23] = [
	(
		"Bundled",
		"Tauri",
		"Bundled",
		"CocoonNode",
		"TauriIPC",
		"Static,ExtensionHost",
	),
	(
		"BundledVineGRPCWeb",
		"Tauri",
		"Bundled",
		"CocoonNode",
		"VineGRPCWeb",
		"Static,ExtensionHost",
	),
	("Electron", "Electron", "Desktop", "ServerNode", "ElectronIPC", "Desktop"),
	(
		"Embedded",
		"Tauri",
		"Embedded",
		"CocoonNode",
		"TauriIPC",
		"Static,ExtensionHost",
	),
	(
		"Grove",
		"Tauri",
		"Static",
		"GroveWASM",
		"TauriIPC",
		"Static,ExtensionHost",
	),
	(
		"GroveWeb",
		"Browser",
		"Bundled",
		"GroveWASM",
		"WebSocketDirect",
		"Static,ExtensionHost",
	),
	(
		"Headless",
		"Node",
		"None",
		"CocoonNode",
		"WebSocketDirect",
		"ExtensionHost",
	),
	(
		"HeadlessWorker",
		"Node",
		"None",
		"WebWorker",
		"WebSocketDirect",
		"Static,ExtensionHostWorker",
	),
	("IPC", "Tauri", "Bundled", "CocoonNode", "TauriChannel", "IPC"),
	("Minimal", "Tauri", "Embedded", "None", "TauriIPC", "Static"),
	("Remote", "Tauri", "RemoteWeb", "ServerNode", "ServerWS", "Static"),
	("Server", "Tauri", "Server", "ServerNode", "ServerWS", "Server"),
	("ServerBrowser", "Browser", "Server", "ServerNode", "ServerWS", "Server"),
	("ServerNode", "Node", "Server", "ServerNode", "ServerWS", "Server"),
	(
		"Sidecar",
		"Tauri",
		"Static",
		"CocoonNode",
		"TauriIPC",
		"Static,ExtensionHost",
	),
	("Sky", "Tauri", "Sky", "CocoonNode", "TauriIPC", "Static,ExtensionHost"),
	(
		"SkyVineGRPCWeb",
		"Tauri",
		"Sky",
		"CocoonNode",
		"VineGRPCWeb",
		"Static,ExtensionHost",
	),
	("Static", "Tauri", "Static", "None", "TauriIPC", "Static"),
	(
		"VineGRPC",
		"Tauri",
		"Static",
		"CocoonNode",
		"VineGRPC",
		"Static,ExtensionHost",
	),
	(
		"VineGRPCWeb",
		"Tauri",
		"Static",
		"CocoonNode",
		"VineGRPCWeb",
		"Static,ExtensionHost",
	),
	(
		"Worker",
		"Tauri",
		"Static",
		"WebWorker",
		"TauriIPC",
		"Static,ExtensionHostWorker",
	),
	(
		"WorkerBrowser",
		"Browser",
		"Bundled",
		"WebWorker",
		"WebSocketDirect",
		"Static,ExtensionHostWorker",
	),
	(
		"WorkerVineGRPCWeb",
		"Tauri",
		"Static",
		"WebWorker",
		"VineGRPCWeb",
		"Static,ExtensionHostWorker",
	),
];

/// Every existing and proposed build profile mapped onto a preset (mirrors
/// `Route.rs` `PROFILES`; none discarded).
pub const PROFILES:[(&str, &str); 39] = [
	("bundler-preparation", "Bundled"),
	("debug", "Sidecar"),
	("debug-bundled-all", "Bundled"),
	("debug-browser-bundled", "WorkerBrowser"),
	("debug-electron", "Electron"),
	("debug-electron-bundled", "Electron"),
	("debug-mountain", "Sidecar"),
	("debug-sessions-bundled", "Bundled"),
	("debug-workbench-bundled", "Bundled"),
	("production", "Sidecar"),
	("release", "Sidecar"),
	("web-browser", "ServerBrowser"),
	("oxc-bundle", "Bundled"),
	("swc-bundle", "Bundled"),
	("debug-bundled", "Bundled"),
	("debug-embedded", "Embedded"),
	("debug-headless", "Headless"),
	("debug-ipc", "IPC"),
	("debug-minimal", "Minimal"),
	("debug-remote", "Remote"),
	("debug-server", "Server"),
	("debug-sidecar", "Sidecar"),
	("debug-sky", "Sky"),
	("debug-static", "Static"),
	("debug-vine-grpc", "VineGRPC"),
	("debug-vine-grpc-web", "VineGRPCWeb"),
	("debug-worker", "Worker"),
	("production-bundled", "Bundled"),
	("production-embedded", "Embedded"),
	("production-headless", "Headless"),
	("production-ipc", "IPC"),
	("production-minimal", "Minimal"),
	("production-remote", "Remote"),
	("production-server", "Server"),
	("production-sidecar", "Sidecar"),
	("production-sky", "Sky"),
	("production-worker", "Worker"),
	("release-embedded", "Embedded"),
	("release-ipc", "IPC"),
];

/// Every `.env.Land.*` overlay (mirrors `Route.rs` `OVERLAYS`; route-relevant
/// maps to a preset, tier-only leaves the route unchanged).
pub const OVERLAYS:[(&str, Option<&str>); 13] = [
	("Bundled", Some("Bundled")),
	("Diagnostics", None),
	("Extensions", None),
	("Full", None),
	("Node", None),
	("NodeFirst", None),
	("PostHog", None),
	("Production", None),
	("Production.Node", None),
	("Production.Shim", None),
	("RustOnly", None),
	("Shim", None),
	("Telemetry", None),
];

/// Returns the invariant rule texts.
pub fn Invariants() -> &'static [&'static str] { &INVARIANTS }

/// Looks up one preset row.
fn Preset(
	Name:&str,
) -> Option<(
	&'static str,
	&'static str,
	&'static str,
	&'static str,
	&'static str,
)> {
	PRESETS
		.iter()
		.find(|Row| Row.0 == Name)
		.map(|Row| (Row.1, Row.2, Row.3, Row.4, Row.5))
}

/// Derives the compile flavours for a combination row.
fn Compile_For(
	_Shell:&str,

	Workbench:&str,

	ExtensionHost:&str,

	Transport:&str,
) -> String {
	match Workbench {
		"Server" => "Server".to_string(),

		"Desktop" => "Desktop".to_string(),

		"None" => {
			if ExtensionHost == "WebWorker" {
				"Static,ExtensionHostWorker".to_string()
			} else {
				"ExtensionHost".to_string()
			}
		},

		"Static" | "Bundled" | "Sky" => {
			if ExtensionHost == "None" {
				"Static".to_string()
			} else if ExtensionHost == "WebWorker" {
				"Static,ExtensionHostWorker".to_string()
			} else if ExtensionHost == "ServerNode" {
				"Server".to_string()
			} else if Transport == "TauriChannel" {
				"IPC".to_string()
			} else {
				"Static,ExtensionHost".to_string()
			}
		},

		_ => "Static".to_string(),
	}
}

/// Validates one four-dimension combination against the Route-Matrix
/// invariants; the refusal names the offending field.
fn Validate_Combination(
	Shell:&str,

	Workbench:&str,

	ExtensionHost:&str,

	Transport:&str,
) -> Result<(), String> {
	if Workbench == "Server" {
		if ExtensionHost != "ServerNode" {
			return Err(format!(
				"Invalid_Route: ExtensionHost={}: Workbench=Server requires \
				 ExtensionHost=ServerNode",
				ExtensionHost
			));
		}

		if Transport != "ServerWS" {
			return Err(format!(
				"Invalid_Route: Transport={}: Workbench=Server requires \
				 Transport=ServerWS",
				Transport
			));
		}

		if !matches!(Shell, "Tauri" | "Browser" | "Node") {
			return Err(format!(
				"Invalid_Route: Shell={}: Workbench=Server requires Shell=Tauri, \
				 Browser or Node",
				Shell
			));
		}

		return Ok(());
	}

	if Workbench == "Desktop" {
		if Shell != "Electron" {
			return Err(format!(
				"Invalid_Route: Shell={}: Workbench=Desktop requires \
				 Shell=Electron",
				Shell
			));
		}

		if Transport != "ElectronIPC" {
			return Err(format!(
				"Invalid_Route: Transport={}: Workbench=Desktop requires \
				 Transport=ElectronIPC",
				Transport
			));
		}

		if !matches!(ExtensionHost, "ServerNode" | "CocoonNode" | "None") {
			return Err(format!(
				"Invalid_Route: ExtensionHost={}: Workbench=Desktop requires \
				 ExtensionHost=ServerNode, CocoonNode or None",
				ExtensionHost
			));
		}

		return Ok(());
	}

	if Workbench == "None" {
		if Shell != "Node" {
			return Err(format!(
				"Invalid_Route: Shell={}: Workbench=None requires Shell=Node \
				 (headless)",
				Shell
			));
		}

		if ExtensionHost == "ServerNode" {
			return Err(format!(
				"Invalid_Route: ExtensionHost={}: Workbench=None requires \
				 ExtensionHost=CocoonNode, ExtensionHostWorker, GroveWASM or \
				 None",
				ExtensionHost
			));
		}

		if !matches!(Transport, "WebSocketDirect" | "None") {
			return Err(format!(
				"Invalid_Route: Transport={}: Workbench=None requires \
				 Transport=WebSocketDirect or None",
				Transport
			));
		}

		return Ok(());
	}

	if matches!(Workbench, "Static" | "Bundled" | "Sky") {
		if Shell == "Electron" {
			return Err(format!(
				"Invalid_Route: Shell={}: Workbench={} cannot use Shell=Electron",
				Shell, Workbench
			));
		}

		if ExtensionHost == "ServerNode" {
			return Err(format!(
				"Invalid_Route: ExtensionHost={}: Workbench={} cannot use \
				 ExtensionHost=ServerNode",
				ExtensionHost, Workbench
			));
		}

		if Shell == "Tauri" {
			if !matches!(
				Transport,
				"TauriIPC"
					| "TauriChannel"
					| "TauriEvents"
					| "VineGRPC"
					| "VineGRPCWeb"
			) {
				return Err(format!(
					"Invalid_Route: Transport={}: Shell=Tauri requires \
					 Transport=TauriIPC, TauriChannel, TauriEvents, VineGRPC \
					 or VineGRPCWeb",
					Transport
				));
			}

			if Transport == "TauriEvents" && Workbench != "Sky" {
				return Err(format!(
					"Invalid_Route: Transport=TauriEvents: legacy TauriEvents \
					 requires Workbench=Sky (got Workbench={})",
					Workbench
				));
			}

			return Ok(());
		}

		if Shell == "Browser" {
			if !matches!(Transport, "WebSocketDirect" | "VineGRPCWeb" | "None")
			{
				return Err(format!(
					"Invalid_Route: Transport={}: Shell=Browser requires \
					 Transport=WebSocketDirect, VineGRPCWeb or None",
					Transport
				));
			}

			if ExtensionHost == "CocoonNode" && Transport == "None" {
				return Err(
					"Invalid_Route: Transport=None: ExtensionHost=CocoonNode \
					 requires Transport=WebSocketDirect"
						.into(),
				);
			}

			return Ok(());
		}

		if Shell == "Node" {
			if !matches!(Transport, "WebSocketDirect" | "None") {
				return Err(format!(
					"Invalid_Route: Transport={}: Shell=Node requires \
					 Transport=WebSocketDirect or None",
					Transport
				));
			}

			if ExtensionHost == "CocoonNode" && Transport == "None" {
				return Err(
					"Invalid_Route: Transport=None: ExtensionHost=CocoonNode \
					 requires Transport=WebSocketDirect"
						.into(),
				);
			}

			return Ok(());
		}
	}

	Err(format!(
		"Invalid_Route: Shell={}: Workbench={} has no valid route",
		Shell, Workbench
	))
}

/// Named `R1`-`R43` routes with explicit status, reason and evidence.
fn Named_Rows() -> Vec<Row> {
	struct Named {
		ID:&'static str,

		Shell:&'static str,

		Workbench:&'static str,

		ExtensionHost:&'static str,

		Transport:&'static str,

		Compile:&'static str,

		Status:&'static str,

		Reason:&'static str,

		Evidence:&'static str,
	}

	{
		let Eliminated:[Named; 43] = [
			Named {
				ID:"R1",

				Shell:"Browser",

				Workbench:"Server",

				ExtensionHost:"ServerNode",

				Transport:"ServerWS",

				Compile:"Server",

				Status:"Valid",

				Reason:"Pure Node server (browser or headless); verified HTTP 200",

				Evidence:"Route-Matrix-2026-12-18.md §2 R1, §8 verified",
			},
			Named {
				ID:"R2",

				Shell:"Tauri",

				Workbench:"Server",

				ExtensionHost:"ServerNode",

				Transport:"ServerWS",

				Compile:"Server",

				Status:"Valid",

				Reason:"Tauri webview + vanilla Node server; verified HTTP 200",

				Evidence:"Route-Matrix-2026-12-18.md §2 R2, §8 verified",
			},
			Named {
				ID:"R3",

				Shell:"Tauri",

				Workbench:"Static",

				ExtensionHost:"CocoonNode",

				Transport:"TauriIPC",

				Compile:"Static,ExtensionHost",

				Status:"Valid",

				Reason:"Tauri webview + static vanilla workbench + Cocoon node ext \
			 host; shim verified with fixture (R3a Sky / R3b Bundled variants \
			 preserved)",
				Evidence:"Route-Matrix-2026-12-18.md §2 R3, §8 verified",
			},
			Named {
				ID:"R4",

				Shell:"Tauri",

				Workbench:"Static",

				ExtensionHost:"None",

				Transport:"TauriIPC",

				Compile:"Static",

				Status:"Gate",

				Reason:"Static workbench no extension host; tree exists, route branch \
			 not wired in Mountain",
				Evidence:"Route-Matrix-2026-12-18.md §2 R4, §8",
			},
			Named {
				ID:"R5",

				Shell:"Tauri",

				Workbench:"Static",

				ExtensionHost:"CocoonNode",

				Transport:"TauriIPC",

				Compile:"IPC",

				Status:"Gate",

				Reason:"Tauri IPC route; declared, not implemented",

				Evidence:"Route-Matrix-2026-12-18.md §2 R5, §8",
			},
			Named {
				ID:"R6",

				Shell:"Tauri",

				Workbench:"Static",

				ExtensionHost:"GroveWASM",

				Transport:"TauriIPC",

				Compile:"Static,ExtensionHost",

				Status:"Gate",

				Reason:"Grove WASM extension host; API parity unfinished",

				Evidence:"Route-Matrix-2026-12-18.md §2 R6",
			},
			Named {
				ID:"R7",

				Shell:"Electron",

				Workbench:"Desktop",

				ExtensionHost:"ServerNode",

				Transport:"ElectronIPC",

				Compile:"Desktop",

				Status:"Gate",

				Reason:"Legacy Electron/Sky Electron workbench; deprecated, not a \
			 target",
				Evidence:"Route-Matrix-2026-12-18.md §2 R7, §8",
			},
			Named {
				ID:"R8",

				Shell:"Browser",

				Workbench:"Sky",

				ExtensionHost:"None",

				Transport:"None",

				Compile:"Static",

				Status:"Gate",

				Reason:"Browser with Sky shell; dev/legacy",

				Evidence:"Route-Matrix-2026-12-18.md §2 R8",
			},
			Named {
				ID:"R9",

				Shell:"Tauri",

				Workbench:"Static",

				ExtensionHost:"CocoonInProcess",

				Transport:"TauriIPC",

				Compile:"Static,ExtensionHost",

				Status:"Gate",

				Reason:"Tauri + static + Cocoon in-process; bring-up only, no \
			 isolation",
				Evidence:"Route-Matrix-2026-12-18.md §6 R9",
			},
			Named {
				ID:"R10",

				Shell:"Tauri",

				Workbench:"Static",

				ExtensionHost:"WebWorker",

				Transport:"TauriIPC",

				Compile:"Static,ExtensionHostWorker",

				Status:"Gate",

				Reason:"Tauri + static + WebWorker extension host; not wired",

				Evidence:"Route-Matrix-2026-12-18.md §6 R10, §8",
			},
			Named {
				ID:"R11",

				Shell:"Tauri",

				Workbench:"Server",

				ExtensionHost:"ServerNode",

				Transport:"ServerWS",

				Compile:"Server",

				Status:"Gate",

				Reason:"Tauri + local server workbench proxied through Mountain; \
			 not wired",
				Evidence:"Route-Matrix-2026-12-18.md §6 R11",
			},
			Named {
				ID:"R12",

				Shell:"Tauri",

				Workbench:"RemoteWeb",

				ExtensionHost:"ServerNode",

				Transport:"ServerWS",

				Compile:"Static",

				Status:"Gate",

				Reason:"Tauri + static workbench + remote vscode-server; not wired",

				Evidence:"Route-Matrix-2026-12-18.md §6 R12, §8",
			},
			Named {
				ID:"R13",

				Shell:"Node",

				Workbench:"Sky",

				ExtensionHost:"CocoonNode",

				Transport:"WebSocketDirect",

				Compile:"Static,ExtensionHost",

				Status:"Gate",

				Reason:"Node server + Sky shell hybrid dev route; not wired",

				Evidence:"Route-Matrix-2026-12-18.md §6 R13",
			},
			Named {
				ID:"R14",

				Shell:"Tauri",

				Workbench:"Bundled",

				ExtensionHost:"CocoonNode",

				Transport:"TauriIPC",

				Compile:"IPC",

				Status:"Gate",

				Reason:"Bundled workbench + Cocoon child + TauriIPC + IPC compile; \
			 not implemented",
				Evidence:"Route-Matrix-2026-12-18.md §6 R14",
			},
			Named {
				ID:"R15",

				Shell:"Browser",

				Workbench:"Static",

				ExtensionHost:"CocoonNode",

				Transport:"WebSocketDirect",

				Compile:"Static,ExtensionHost",

				Status:"Gate",

				Reason:"Browser + standalone Cocoon over WebSocket (Mist); \
			 legacy WS direct",
				Evidence:"Route-Matrix-2026-12-18.md §6 R15, §8",
			},
			Named {
				ID:"R16",

				Shell:"Tauri",

				Workbench:"Static",

				ExtensionHost:"CocoonNode",

				Transport:"TauriIPC",

				Compile:"Static,ExtensionHost",

				Status:"Gate",

				Reason:"Multi-host: N extension hosts sharing one main-thread peer; \
			 not wired",
				Evidence:"Route-Matrix-2026-12-18.md §6 R16",
			},
			Named {
				ID:"R17",

				Shell:"Tauri",

				Workbench:"Server",

				ExtensionHost:"ServerNode",

				Transport:"TauriIPC",

				Compile:"Server",

				Status:"Invalid",

				Reason:"Invalid_Route: Transport=TauriIPC: Workbench=Server requires \
			 Transport=ServerWS",
				Evidence:"Route-Matrix-2026-12-18.md §6 R17; §4 invariants",
			},
			Named {
				ID:"R18",

				Shell:"Tauri",

				Workbench:"Static",

				ExtensionHost:"GroveWASM",

				Transport:"TauriIPC",

				Compile:"Static,ExtensionHost",

				Status:"Gate",

				Reason:"Grove WASM in webview/worker; no Node sidecar, parity \
			 unfinished",
				Evidence:"Route-Matrix-2026-12-18.md §6 R18",
			},
			Named {
				ID:"R19",

				Shell:"Tauri",

				Workbench:"Static",

				ExtensionHost:"None",

				Transport:"TauriIPC",

				Compile:"Static",

				Status:"Gate",

				Reason:"Static workbench, no ext host, no server; \
			 docs/preview/disabled mode",
				Evidence:"Route-Matrix-2026-12-18.md §6 R19, §8",
			},
			Named {
				ID:"R20",

				Shell:"Tauri",

				Workbench:"RemoteWeb",

				ExtensionHost:"ServerNode",

				Transport:"ServerWS",

				Compile:"Static",

				Status:"Gate",

				Reason:"Remote/tunnel route; Mountain only shell",

				Evidence:"Route-Matrix-2026-12-18.md §6 R20, §8",
			},
			Named {
				ID:"R21",

				Shell:"Tauri",

				Workbench:"Static",

				ExtensionHost:"WebWorker",

				Transport:"TauriIPC",

				Compile:"Static,ExtensionHostWorker",

				Status:"Gate",

				Reason:"Tauri + static workbench + ExtensionHostWorker; not wired",

				Evidence:"Variants-2026-12-18.md §3 R21",
			},
			Named {
				ID:"R22",

				Shell:"Tauri",

				Workbench:"Bundled",

				ExtensionHost:"WebWorker",

				Transport:"TauriIPC",

				Compile:"Static,ExtensionHostWorker",

				Status:"Gate",

				Reason:"Tauri + bundled workbench + ExtensionHostWorker; not wired",

				Evidence:"Variants-2026-12-18.md §3 R22",
			},
			Named {
				ID:"R23",

				Shell:"Browser",

				Workbench:"Bundled",

				ExtensionHost:"WebWorker",

				Transport:"WebSocketDirect",

				Compile:"Static,ExtensionHostWorker",

				Status:"Gate",

				Reason:"Browser + bundled workbench + ExtensionHostWorker; pure web \
			 not wired",
				Evidence:"Variants-2026-12-18.md §3 R23",
			},
			Named {
				ID:"R24",

				Shell:"Tauri",

				Workbench:"Static",

				ExtensionHost:"CocoonNode",

				Transport:"TauriIPC",

				Compile:"Static,ExtensionHost",

				Status:"Gate",

				Reason:"Tauri + static + Cocoon child + NodeBridge vs Rust parent \
			 hop variants; not wired",
				Evidence:"Variants-2026-12-18.md §3 R24",
			},
			Named {
				ID:"R25",

				Shell:"Tauri",

				Workbench:"Sky",

				ExtensionHost:"CocoonNode",

				Transport:"TauriEvents",

				Compile:"Static,ExtensionHost",

				Status:"Gate",

				Reason:"Tauri + Sky + Cocoon + TauriEvents legacy sky:// bridge",

				Evidence:"Variants-2026-12-18.md §3 R25",
			},
			Named {
				ID:"R26",

				Shell:"Tauri",

				Workbench:"Static",

				ExtensionHost:"CocoonNode",

				Transport:"TauriChannel",

				Compile:"IPC",

				Status:"Gate",

				Reason:"Tauri + static + Cocoon + TauriChannel vanilla \
			 IMainProcessService/ChannelClient framing; not wired",
				Evidence:"Variants-2026-12-18.md §3 R26",
			},
			Named {
				ID:"R27",

				Shell:"Tauri",

				Workbench:"Server",

				ExtensionHost:"ServerNode",

				Transport:"ServerWS",

				Compile:"Server",

				Status:"Gate",

				Reason:"Tauri + server workbench proxied through Mountain; not wired",

				Evidence:"Variants-2026-12-18.md §3 R27",
			},
			Named {
				ID:"R28",

				Shell:"Tauri",

				Workbench:"Server",

				ExtensionHost:"ServerNode",

				Transport:"ServerWS",

				Compile:"Server",

				Status:"Gate",

				Reason:"Tauri + server workbench + remote extension host tunnel; not \
			 wired",
				Evidence:"Variants-2026-12-18.md §3 R28",
			},
			Named {
				ID:"R29",

				Shell:"Tauri",

				Workbench:"Server",

				ExtensionHost:"ServerNode",

				Transport:"ServerWS",

				Compile:"Server",

				Status:"Gate",

				Reason:"Node server + Tauri webview + external browser \
			 simultaneously; not wired",
				Evidence:"Variants-2026-12-18.md §3 R29",
			},
			Named {
				ID:"R30",

				Shell:"Tauri",

				Workbench:"Embedded",

				ExtensionHost:"CocoonNode",

				Transport:"TauriIPC",

				Compile:"Static,ExtensionHost",

				Status:"Gate",

				Reason:"Tauri + embedded workbench (asset/embed protocol, no HTTP) + \
			 Cocoon; embedded incomplete",
				Evidence:"Variants-2026-12-18.md §3 R30; Monitor-Build-Organization.md",
			},
			Named {
				ID:"R31",

				Shell:"Tauri",

				Workbench:"Embedded",

				ExtensionHost:"None",

				Transport:"TauriIPC",

				Compile:"Static",

				Status:"Gate",

				Reason:"Tauri + embedded workbench + no ext host minimal; incomplete",

				Evidence:"Variants-2026-12-18.md §3 R31",
			},
			Named {
				ID:"R32",

				Shell:"Tauri",

				Workbench:"Bundled",

				ExtensionHost:"CocoonInProcess",

				Transport:"TauriIPC",

				Compile:"Static,ExtensionHost",

				Status:"Gate",

				Reason:"Tauri + bundled workbench + Cocoon in-process; bring-up only",

				Evidence:"Variants-2026-12-18.md §3 R32",
			},
			Named {
				ID:"R33",

				Shell:"Node",

				Workbench:"None",

				ExtensionHost:"CocoonNode",

				Transport:"WebSocketDirect",

				Compile:"ExtensionHost",

				Status:"Gate",

				Reason:"Headless/CI Rest ExtensionHost + Cocoon shim, no workbench \
			 or shell; route smoke gate pending",
				Evidence:"Variants-2026-12-18.md §3 R33",
			},
			Named {
				ID:"R34",

				Shell:"Node",

				Workbench:"None",

				ExtensionHost:"WebWorker",

				Transport:"WebSocketDirect",

				Compile:"Static,ExtensionHostWorker",

				Status:"Gate",

				Reason:"Headless worker ExtensionHostWorker in Node worker/isolate; \
			 not wired",
				Evidence:"Variants-2026-12-18.md §3 R34",
			},
			Named {
				ID:"R35",

				Shell:"Tauri",

				Workbench:"Static",

				ExtensionHost:"CocoonNode",

				Transport:"TauriIPC",

				Compile:"Static,ExtensionHost",

				Status:"Gate",

				Reason:"Multi-window: N Tauri windows sharing one \
			 server/Cocoon/Mountain; not wired",
				Evidence:"Variants-2026-12-18.md §3 R35",
			},
			Named {
				ID:"R36",

				Shell:"Tauri",

				Workbench:"Static",

				ExtensionHost:"CocoonNode",

				Transport:"TauriIPC",

				Compile:"Static,ExtensionHost",

				Status:"Gate",

				Reason:"Multi-workspace: N Cocoon children per workspace; not wired",

				Evidence:"Variants-2026-12-18.md §3 R36",
			},
			Named {
				ID:"R37",

				Shell:"Tauri",

				Workbench:"Static",

				ExtensionHost:"WebWorker",

				Transport:"TauriIPC",

				Compile:"Static,ExtensionHostWorker",

				Status:"Gate",

				Reason:"Multi-host local Node + web worker + remote ext hosts \
			 concurrently; not wired",
				Evidence:"Variants-2026-12-18.md §3 R37",
			},
			Named {
				ID:"R38",

				Shell:"Tauri",

				Workbench:"RemoteWeb",

				ExtensionHost:"ServerNode",

				Transport:"ServerWS",

				Compile:"Static",

				Status:"Gate",

				Reason:"Remote tunnel Tauri shell + remote server + web workbench; \
			 local Mountain only shell",
				Evidence:"Variants-2026-12-18.md §3 R38",
			},
			Named {
				ID:"R39",

				Shell:"Tauri",

				Workbench:"Embedded",

				ExtensionHost:"CocoonNode",

				Transport:"TauriIPC",

				Compile:"Static,ExtensionHost",

				Status:"Gate",

				Reason:"Portable single-file Rest Bundle + esbuild Cocoon bundle + \
			 Tauri embedded payload; not wired",
				Evidence:"Variants-2026-12-18.md §3 R39",
			},
			Named {
				ID:"R40",

				Shell:"Browser",

				Workbench:"Bundled",

				ExtensionHost:"WebWorker",

				Transport:"None",

				Compile:"Static,ExtensionHostWorker",

				Status:"Gate",

				Reason:"Offline/PWA Browser bundled + service worker + \
			 ExtensionHostWorker; not wired",
				Evidence:"Variants-2026-12-18.md §3 R40",
			},
			Named {
				ID:"R41",

				Shell:"Tauri",

				Workbench:"Static",

				ExtensionHost:"CocoonNode",

				Transport:"TauriIPC",

				Compile:"Static,ExtensionHost",

				Status:"Gate",

				Reason:"Dev hot reload Vite/Astro + Cocoon watch + Rest watch + \
			 Mountain reload; not wired",
				Evidence:"Variants-2026-12-18.md §3 R41",
			},
			Named {
				ID:"R42",

				Shell:"Tauri",

				Workbench:"Static",

				ExtensionHost:"CocoonNode",

				Transport:"TauriIPC",

				Compile:"Static,ExtensionHost",

				Status:"Valid",

				Reason:"Test/smoke fixture extension + Cocoon shim; current \
			 verified path",
				Evidence:"Route-Matrix-2026-12-18.md §8 R3 shim verified with \
			 fixture; Variants R42",
			},
			Named {
				ID:"R43",

				Shell:"Tauri",

				Workbench:"Static",

				ExtensionHost:"None",

				Transport:"TauriIPC",

				Compile:"Static",

				Status:"Gate",

				Reason:"Minimal shell Tauri static workbench, no ext host, no IPC \
			 beyond window/file basics; not wired",
				Evidence:"Variants-2026-12-18.md §3 R43",
			},
		];

		Eliminated
	}
	.iter()
	.map(|Item| {
		Row {
			ID:Item.ID.to_string(),
			Kind:"Route".to_string(),
			Route:Item.ID.to_string(),
			Shell:Item.Shell.to_string(),
			Workbench:Item.Workbench.to_string(),
			ExtensionHost:Item.ExtensionHost.to_string(),
			Transport:Item.Transport.to_string(),
			Compile:Item.Compile.to_string(),
			Status:Item.Status.to_string(),
			Reason:Item.Reason.to_string(),
			Evidence:Item.Evidence.to_string(),
		}
	})
	.collect()
}

/// All route/variant coverage rows, sorted by `ID`.
pub fn Rows() -> Vec<Row> {
	let mut Out:Vec<Row> = Named_Rows();

	for Shell in SHELLS {
		for Workbench in WORKBENCHES {
			for ExtensionHost in EXTENSION_HOSTS {
				for Transport in TRANSPORTS {
					let Compile =
						Compile_For(Shell, Workbench, ExtensionHost, Transport);

					let (Status, Reason) =
						match Validate_Combination(
							Shell,
							Workbench,
							ExtensionHost,
							Transport,
						) {
							Ok(()) => (
								"Valid".to_string(),
								"valid route combination under Route-Matrix \
								 invariants"
									.to_string(),
							),

							Err(Error) => ("Invalid".to_string(), Error),
						};

					Out.push(Row {
						ID:format!(
							"Combination/{}/{}/{}/{}",
							Shell, Workbench, ExtensionHost, Transport
						),
						Kind:"Combination".to_string(),
						Route:"Combination".to_string(),
						Shell:Shell.to_string(),
						Workbench:Workbench.to_string(),
						ExtensionHost:ExtensionHost.to_string(),
						Transport:Transport.to_string(),
						Compile,
						Status:Status.clone(),
						Reason,
						Evidence:if Status == "Valid" {
							"Variants-2026-12-18.md §8".to_string()
						} else {
							"Route-Matrix-2026-12-18.md §4 invariants"
								.to_string()
						},
					});
				}
			}
		}
	}

	for (Name, Preset_Name) in PROFILES {
		let (Shell, Workbench, ExtensionHost, Transport, Compile) =
			Preset(Preset_Name).unwrap_or(("", "", "", "", ""));

		Out.push(Row {
			ID:format!("Profile/{}", Name),
			Kind:"Profile".to_string(),
			Route:Preset_Name.to_string(),
			Shell:Shell.to_string(),
			Workbench:Workbench.to_string(),
			ExtensionHost:ExtensionHost.to_string(),
			Transport:Transport.to_string(),
			Compile:Compile.to_string(),
			Status:"Valid".to_string(),
			Reason:format!("profile maps to preset {}; preserved", Preset_Name),
			Evidence:"Mountain/Configuration/Source/Route.rs PROFILES"
				.to_string(),
		});
	}

	for (Name, Implied) in OVERLAYS {
		let (
			Route,
			Shell,
			Workbench,
			ExtensionHost,
			Transport,
			Compile,
			Reason,
		) = match Implied.and_then(Preset) {
			Some((Shell, Workbench, ExtensionHost, Transport, Compile)) => {
				(
					Implied.unwrap_or("Unchanged").to_string(),
					Shell.to_string(),
					Workbench.to_string(),
					ExtensionHost.to_string(),
					Transport.to_string(),
					Compile.to_string(),
					format!(
						"route-relevant overlay maps to preset {}; preserved",
						Implied.unwrap_or("")
					),
				)
			},

			None => {
				(
					"Unchanged".to_string(),
					String::new(),
					String::new(),
					String::new(),
					String::new(),
					String::new(),
					"tier-only overlay; route unchanged; preserved".to_string(),
				)
			},
		};

		Out.push(Row {
			ID:format!("Overlay/{}", Name),
			Kind:"Overlay".to_string(),
			Route,
			Shell,
			Workbench,
			ExtensionHost,
			Transport,
			Compile,
			Status:"Valid".to_string(),
			Reason,
			Evidence:format!(".env.Land.{}", Name),
		});
	}

	Out.sort_by(|Left, Right| Left.ID.cmp(&Right.ID));

	Out
}

/// Projects every record row into a Policy route row with strategy, witness,
/// evidence and digest.
pub fn Policy_Rows() -> Vec<Policy_Row> {
	let mut Out:Vec<Policy_Row> = Rows()
		.into_iter()
		.map(|Row| {
			let Strategy = if Row.Status == "Valid" {
				"Fuzz".to_string()
			} else {
				"Skip".to_string()
			};

			let Witness =
				vec![format!("Routes.json/{}", Row.ID), Row.Evidence.clone()];

			let mut Policy = Policy_Row {
				ID:Row.ID,
				Kind:Row.Kind,
				Route:Row.Route,
				Shell:Row.Shell,
				Workbench:Row.Workbench,
				ExtensionHost:Row.ExtensionHost,
				Transport:Row.Transport,
				Compile:Row.Compile,
				Status:Row.Status,
				Strategy,
				Reason:Row.Reason,
				Witness,
				Evidence:Row.Evidence,
				Digest:String::new(),
			};

			let Canonical = json!({
				"Compile": Policy.Compile,
				"Evidence": Policy.Evidence,
				"ExtensionHost": Policy.ExtensionHost,
				"ID": Policy.ID,
				"Kind": Policy.Kind,
				"Reason": Policy.Reason,
				"Route": Policy.Route,
				"Shell": Policy.Shell,
				"Status": Policy.Status,
				"Strategy": Policy.Strategy,
				"Transport": Policy.Transport,
				"Witness": Policy.Witness,
				"Workbench": Policy.Workbench,
			});

			Policy.Digest = crate::Digest::Text(&Canonical.to_string());

			Policy
		})
		.collect();

	Out.sort_by(|Left, Right| Left.ID.cmp(&Right.ID));

	Out
}

/// Renders the deterministic `Routes.json` document.
pub fn Document() -> Value {
	let Rows = Rows();

	let Route_Count = Rows.iter().filter(|Row| Row.Kind == "Route").count();

	let Combination_Count =
		Rows.iter().filter(|Row| Row.Kind == "Combination").count();

	let Profile_Count = Rows.iter().filter(|Row| Row.Kind == "Profile").count();

	let Overlay_Count = Rows.iter().filter(|Row| Row.Kind == "Overlay").count();

	let Valid_Count = Rows.iter().filter(|Row| Row.Status == "Valid").count();

	let Invalid_Count =
		Rows.iter().filter(|Row| Row.Status == "Invalid").count();

	let Gate_Count = Rows.iter().filter(|Row| Row.Status == "Gate").count();

	let Combination_Valid = Rows
		.iter()
		.filter(|Row| Row.Kind == "Combination" && Row.Status == "Valid")
		.count();

	let Combination_Invalid = Rows
		.iter()
		.filter(|Row| Row.Kind == "Combination" && Row.Status == "Invalid")
		.count();

	let Rows_Value = serde_json::to_value(&Rows).unwrap_or_else(|_| json!([]));

	json!({
		"basis": "Route-Matrix-2026-12-18.md + Variants-2026-12-18.md + Mountain Route.rs (explicit spec table)",
		"counts": {
			"combinations": Combination_Count,
			"combinationsInvalid": Combination_Invalid,
			"combinationsValid": Combination_Valid,
			"gate": Gate_Count,
			"invalid": Invalid_Count,
			"overlays": Overlay_Count,
			"profiles": Profile_Count,
			"routes": Route_Count,
			"total": Rows.len(),
			"valid": Valid_Count,
		},
		"dimensions": {
			"ExtensionHost": EXTENSION_HOSTS,
			"Shell": SHELLS,
			"Transport": TRANSPORTS,
			"Workbench": WORKBENCHES,
			"finer": {
				"ExtensionHost": ["CocoonInProcess", "WebWorker", "WASM"],
				"Transport": ["MessagePort"],
				"Workbench": ["Embedded", "RemoteWeb"],
			},
		},
		"invariants": INVARIANTS,
		"routes": Rows_Value,
		"rows": Rows_Value.clone(),
		"schema": "Routes/0.0.1",
	})
}
