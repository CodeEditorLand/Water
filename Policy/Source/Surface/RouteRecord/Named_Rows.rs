//! # Policy::Surface::RouteRecord::Named_Rows: Named_Rows
//!
//! ## Contract
//!
//! - Leaf `Named_Rows` of `Policy::Surface::RouteRecord`; the parent router
//!   contract applies.
//!
//! ## Limits
//!
//! - A declarative route inventory only: `Gate` and `Invalid` statuses record
//!   the current Mountain route wiring state (`declared, not implemented`,
//!   legacy/deprecated, or refused by the combination invariants). They are
//!   intentional data, not unfinished Water code; Water never opens a Tauri IPC
//!   route branch or changes a runtime route's status on its own.
//! - `R5` and `R14` stay `Gate` until Mountain wires their Tauri IPC compile
//!   branches; their rows are preserved so no configuration is discarded.

pub(in crate::Surface::RouteRecord) fn Fn() -> Vec<Row> {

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

use serde::{Deserialize, Serialize};

use serde_json::{Value, json};

use crate::Surface::RouteRecord::{
	Combination::{
		Compile_For::Fn as Compile_For,
		Preset::Fn as Preset,
		Validate_Combination::Fn as Validate_Combination,
	},
	Constants::{
		Extension_Hosts::Const as EXTENSION_HOSTS,
		Invariants::Const as INVARIANTS,
		Overlays::Const as OVERLAYS,
		Presets::Const as PRESETS,
		Profiles::Const as PROFILES,
		Shells::Const as SHELLS,
		Transports::Const as TRANSPORTS,
		Workbenches::Const as WORKBENCHES,
	},
	Document::Fn as Document,
	Invariants::Fn as Invariants,
	Policy_Row::Struct as Policy_Row,
	Policy_Rows::Fn as Policy_Rows,
	Row::Struct as Row,
	Rows::Fn as Rows,
};
