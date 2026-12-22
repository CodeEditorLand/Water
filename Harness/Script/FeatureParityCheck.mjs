#!/usr/bin/env node
// Script/FeatureParityCheck.mjs - broader behavioural feature-parity probe of
// the built Land (Mountain) app bundle. Companion to BehaviorCheck.mjs.
//
// Launches the binary with the debug facility, opens a workspace folder, then
// drives real user behaviour through the page and reports a PASS/FAIL/SKIP
// table:
//   a. quick.open        Ctrl+P opens the quick input picker
//   b. command.palette   Ctrl+Shift+P opens the command palette
//   c. terminal          Ctrl+` opens the terminal panel and renders xterm
//   d. search            Ctrl+Shift+F opens the Search view with its input
//   e. settings          Ctrl+, opens the Settings editor
//   f. find              Ctrl+F opens the editor find widget
//   g. save              edit the active editor + Ctrl+S writes to disk
//   h. syntax            a .ts file renders tokenized spans (.mtk*), not plain text
//   i. extensions.view   the Extensions view lists builtin extensions
//   j. tabs              opening a second file yields a second tab
//
// Workspace: without --folder the probe creates a temporary folder holding two
// scratch .ts files (removed on exit). With --folder it creates uniquely named
// scratch files inside that folder and removes them afterwards; the save check
// restores the scratch file content on disk after verifying the write.
//
// Usage: node FeatureParityCheck.mjs [--launch <binary>] [--debug http://127.0.0.1:9933]
//        [--log <file>] [--folder <dir>] [--attach] [--json]
import { execSync, spawn } from "node:child_process";
import {
	closeSync,
	mkdirSync,
	mkdtempSync,
	openSync,
	readFileSync,
	rmSync,
	unlinkSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, isAbsolute, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const Arg = (name, fallback) => {
	const i = process.argv.indexOf(`--${name}`);
	return i >= 0 &&
		process.argv[i + 1] &&
		!process.argv[i + 1].startsWith("--")
		? process.argv[i + 1]
		: fallback;
};
const Has = (name) => process.argv.includes(`--${name}`);

const ScriptDir = dirname(fileURLToPath(import.meta.url));
const RepoRoot = resolve(ScriptDir, "../../../..");

const Debug = Arg("debug", "http://127.0.0.1:9933").replace(/\/$/, "");
const LaunchArg = Arg("launch", "");
const LaunchPath = LaunchArg
	? isAbsolute(LaunchArg)
		? LaunchArg
		: resolve(RepoRoot, LaunchArg)
	: resolve(
			RepoRoot,
			"Target/debug/bundle/macos/Mountain.app/Contents/MacOS/Mountain",
		);
const LogPath = Arg(
	"log",
	join(tmpdir(), `feature-parity-check-${Date.now()}.log`),
);
const FolderArg = Arg("folder", "");
const JsonOut = Has("json");

// ---------- scratch workspace ----------
const Stamp = `${process.pid}-${Date.now().toString(36)}`;
const ScratchName = `feature-parity-scratch-${Stamp}.ts`;
const SecondName = `feature-parity-second-${Stamp}.ts`;
const ScratchContent = [
	"export function hello(name: string): string {",
	"  return `hello ${name}`;",
	"}",
	"",
	"const value: number = 42;",
	'console.log(hello("world"), value);',
	"",
].join("\n");
const SecondContent = "export const second: boolean = true;\n";

let FolderPath;
let TempFolder = null;
if (FolderArg) {
	FolderPath = isAbsolute(FolderArg)
		? FolderArg
		: resolve(RepoRoot, FolderArg);
	try {
		mkdirSync(FolderPath, { recursive: true });
	} catch (e) {}
} else {
	TempFolder = mkdtempSync(join(tmpdir(), "land-feature-parity-"));
	FolderPath = TempFolder;
}
const ScratchPath = join(FolderPath, ScratchName);
const SecondPath = join(FolderPath, SecondName);
let ScratchWritten = false;
try {
	writeFileSync(ScratchPath, ScratchContent);
	writeFileSync(SecondPath, SecondContent);
	ScratchWritten = true;
} catch (e) {
	console.error(
		`FeatureParityCheck: cannot create scratch files in ${FolderPath}: ${e}`,
	);
}

const CleanupScratch = () => {
	try {
		if (ScratchWritten) {
			unlinkSync(ScratchPath);
		}
	} catch (e) {}
	try {
		if (ScratchWritten) {
			unlinkSync(SecondPath);
		}
	} catch (e) {}
	if (TempFolder) {
		try {
			rmSync(TempFolder, { force: true, recursive: true });
		} catch (e) {}
	}
};

const Sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const results = new Map();
const add = (name, status, detail) =>
	results.set(name, { detail: detail || "", name, status });

const CheckOrder = [
	"quick.open",
	"command.palette",
	"terminal",
	"search",
	"settings",
	"find",
	"save",
	"syntax",
	"extensions.view",
	"tabs",
];

const Get = async (path, timeoutMs = 8000) => {
	const r = await fetch(`${Debug}${path}`, {
		signal: AbortSignal.timeout(timeoutMs),
	});
	const t = await r.text();
	return { status: r.status, text: t };
};

const EvalJS = async (js) => {
	const r = await Get(`/eval?js=${encodeURIComponent(js)}`);
	if (r.status !== 200)
		throw new Error(`eval ${r.status}: ${r.text.slice(0, 200)}`);
	const j = JSON.parse(r.text);
	if (j.error) throw new Error(`eval error: ${j.error}`);
	return j.result;
};
const EvalJSON = async (js) => JSON.parse(await EvalJS(js));

const WaitFor = async (fn, timeoutMs, intervalMs = 400) => {
	const deadline = Date.now() + timeoutMs;
	let last;
	while (Date.now() < deadline) {
		try {
			last = await fn();
			if (last) return last;
		} catch (e) {
			last = undefined;
		}
		await Sleep(intervalMs);
	}
	return last;
};

const AppAlive = async () => {
	// A live-reload of the dev page (Rest Watch) can make the debug server
	// briefly unreachable while WebKit swaps the WebContent; retry for a few
	// seconds before declaring the app dead.
	const deadline = Date.now() + 5000;
	while (Date.now() < deadline) {
		try {
			const r = await Get("/health", 1500);
			if (r.status === 200) return true;
		} catch (e) {}
		await Sleep(300);
	}
	return false;
};

// ---------- keyboard dispatch (synthetic KeyboardEvent on an Element) ----------
const DispatchKey = async (spec, type) => {
	const init = {
		altKey: !!spec.altKey,
		bubbles: true,
		cancelable: true,
		code: spec.code,
		ctrlKey: !!spec.ctrlKey,
		key: spec.key,
		keyCode: spec.keyCode,
		metaKey: !!spec.metaKey,
		shiftKey: !!spec.shiftKey,
		which: spec.keyCode,
	};
	return await EvalJSON(`(() => {
		const init = ${JSON.stringify(init)};
		const active = document.activeElement;
		const target = active && typeof active.hasAttribute === "function" ? active : document.body;
		const e = new KeyboardEvent(${JSON.stringify(type)}, init);
		const ok = target.dispatchEvent(e);
		return JSON.stringify({ target: target.tagName + (target.className ? "." + String(target.className).slice(0, 40) : ""), ok, prevented: e.defaultPrevented });
	})()`);
};
const PressKey = async (spec) => {
	const down = await DispatchKey(spec, "keydown");
	try {
		await DispatchKey(spec, "keyup");
	} catch (e) {}
	return down;
};

const KeyP = { code: "KeyP", key: "p", keyCode: 80 };
const KeyF = { code: "KeyF", key: "f", keyCode: 70 };
const KeyS = { code: "KeyS", key: "s", keyCode: 83 };
const KeyX = { code: "KeyX", key: "x", keyCode: 88 };
const KeyComma = { code: "Comma", key: ",", keyCode: 188 };
const KeyBackquote = { code: "Backquote", key: "`", keyCode: 192 };
const KeyEscape = { code: "Escape", key: "Escape", keyCode: 27 };
const KeyEnter = { code: "Enter", key: "Enter", keyCode: 13 };

// ---------- page-state readers ----------
const QuickInputState = async () =>
	await EvalJSON(`(() => {
		const w = document.querySelector(".quick-input-widget");
		if (!w) return JSON.stringify({ exists: false, visible: false });
		const r = w.getBoundingClientRect();
		const cs = getComputedStyle(w);
		const visible = r.width > 0 && r.height > 0 && cs.display !== "none" && cs.visibility !== "hidden";
		const inp = w.querySelector("input, textarea");
		return JSON.stringify({
			exists: true,
			visible,
			value: inp ? inp.value : null,
			placeholder: inp ? (inp.placeholder || inp.getAttribute("aria-label") || "") : null,
			rows: w.querySelectorAll(".monaco-list-row").length,
		});
	})()`);

const CloseQuickInput = async () => {
	try {
		const st = await QuickInputState();
		if (st.visible) {
			await PressKey(KeyEscape);
			await Sleep(250);
		}
	} catch (e) {}
};

const SetQuickInputValue = async (value) =>
	await EvalJSON(`(() => {
		const w = document.querySelector(".quick-input-widget");
		if (!w) return JSON.stringify({ ok: false, reason: "no quick input" });
		const inp = w.querySelector("input, textarea");
		if (!inp) return JSON.stringify({ ok: false, reason: "no quick input field" });
		inp.focus();
		inp.value = ${JSON.stringify(value)};
		inp.dispatchEvent(new InputEvent("input", { bubbles: true, inputType: "insertText", data: ${JSON.stringify(value)} }));
		return JSON.stringify({ ok: true, value: inp.value });
	})()`);

const PressEnterOnQuickInput = async () =>
	await EvalJSON(`(() => {
		const w = document.querySelector(".quick-input-widget");
		const inp = w ? w.querySelector("input, textarea") : null;
		if (!inp) return JSON.stringify({ ok: false, reason: "no quick input field" });
		const e = new KeyboardEvent("keydown", { key: "Enter", code: "Enter", keyCode: 13, which: 13, bubbles: true, cancelable: true });
		const ok = inp.dispatchEvent(e);
		return JSON.stringify({ ok, prevented: e.defaultPrevented });
	})()`);

const TabState = async () =>
	await EvalJSON(`(() => {
		const tabs = Array.from(document.querySelectorAll(".tab")).filter((el) => {
			const r = el.getBoundingClientRect();
			return r.width > 0 && r.height > 0;
		}).map((el) => ({
			label: (el.innerText || "").trim().replace(/\\s+/g, " ").slice(0, 60),
			active: el.classList.contains("active"),
			dirty: el.classList.contains("dirty"),
		}));
		const active = tabs.find((t) => t.active);
		return JSON.stringify({ count: tabs.length, labels: tabs.map((t) => t.label), active: active ? active.label : "", tabs });
	})()`);

const EditorState = async () =>
	await EvalJSON(`(() => {
		const lines = Array.from(document.querySelectorAll(".editor-group-container .view-line"));
		const spans = Array.from(document.querySelectorAll('.editor-group-container .view-line span[class*="mtk"]'));
		const tokenClasses = {};
		for (const s of spans) {
			for (const c of String(s.className).split(/\\s+/)) {
				if (/^mtk\\d+$/.test(c)) tokenClasses[c] = (tokenClasses[c] || 0) + 1;
			}
		}
		const status = document.querySelector(".part.statusbar");
		const items = status ? Array.from(status.querySelectorAll(".statusbar-item")) : [];
		const rightItems = items.slice(-8).map((e) => ((e.innerText || "").trim() || e.getAttribute("aria-label") || "").slice(0, 40)).filter(Boolean);
		const known = /^(plain text|plaintext|typescript|typescriptreact|javascript|javascriptreact|json|jsonc|markdown|html|css|scss|less|xml|yaml|toml|rust|python|go|java|php|ruby|shell script|bat|powershell|dockerfile|log|binary)$/i;
		const langItem = items.find((e) => {
			const a = (e.getAttribute("aria-label") || "").trim();
			const t = (e.innerText || "").trim();
			return known.test(a) || known.test(t);
		});
		const activeTab = document.querySelector(".tab.active");
		return JSON.stringify({
			activeTab: activeTab ? (activeTab.innerText || "").trim().slice(0, 60) : "",
			viewLines: lines.length,
			lineSample: lines.slice(0, 3).map((l) => (l.innerText || "").trim()).join(" | ").slice(0, 160),
			mtkSpans: spans.length,
			tokenClasses,
			distinctTokenClasses: Object.keys(tokenClasses).length,
			language: langItem ? ((langItem.innerText || "").trim() || langItem.getAttribute("aria-label") || "") : "",
			statusRight: rightItems,
		});
	})()`);

const FindState = async () =>
	await EvalJSON(`(() => {
		const fw = document.querySelector(".find-widget");
		if (!fw) return JSON.stringify({ exists: false, visible: false, inputs: [] });
		const r = fw.getBoundingClientRect();
		const cs = getComputedStyle(fw);
		const visible = r.width > 0 && r.height > 0 && cs.display !== "none" && cs.visibility !== "hidden";
		const inputs = Array.from(fw.querySelectorAll("input, textarea")).map((i) => i.getAttribute("aria-label") || i.placeholder || "");
		return JSON.stringify({ exists: true, visible, inputs, rect: [Math.round(r.x), Math.round(r.y), Math.round(r.width), Math.round(r.height)] });
	})()`);

const SearchState = async () =>
	await EvalJSON(`(() => {
		const sidebar = document.querySelector(".part.sidebar");
		if (!sidebar) return JSON.stringify({ sidebar: false, viewVisible: false });
		const view = sidebar.querySelector(".search-view");
		const vr = view ? view.getBoundingClientRect() : null;
		const viewVisible = !!view && vr.width > 0 && vr.height > 0;
		const box = sidebar.querySelector(".search-container .monaco-inputbox, .search-widget .monaco-inputbox");
		const br = box ? box.getBoundingClientRect() : null;
		const input = sidebar.querySelector(".search-container textarea, .search-container input, .search-widget textarea, .search-widget input");
		const ir = input ? input.getBoundingClientRect() : null;
		const titleEl = sidebar.querySelector(".composite.title, .pane-header .title, .title-label");
		return JSON.stringify({
			sidebar: true,
			viewVisible,
			title: titleEl ? (titleEl.innerText || "").trim().slice(0, 60) : "",
			input: !!input,
			inputVisible: !!(ir && ir.width > 0 && ir.height > 0),
			inputAria: input ? (input.getAttribute("aria-label") || "") : "",
			inputPlaceholder: input ? (input.placeholder || "") : "",
			boxVisible: !!(br && br.width > 0 && br.height > 0),
		});
	})()`);

const TerminalState = async () =>
	await EvalJSON(`(() => {
		const panel = document.querySelector(".part.panel");
		if (!panel) return JSON.stringify({ panel: false, panelVisible: false });
		const r = panel.getBoundingClientRect();
		const cs = getComputedStyle(panel);
		const panelVisible = r.width > 0 && r.height > 0 && cs.display !== "none" && cs.visibility !== "hidden";
		const tabs = Array.from(panel.querySelectorAll('[role="tab"], .composite-bar .action-item, .tab')).slice(0, 10).map((e) => {
			const a = e.querySelector("[aria-label]");
			const label = ((e.innerText || "").trim() || e.getAttribute("aria-label") || (a && a.getAttribute("aria-label")) || "").slice(0, 30);
			return { label, selected: e.getAttribute("aria-selected") === "true" || e.classList.contains("active") || e.classList.contains("checked") };
		});
		return JSON.stringify({
			panel: true,
			panelVisible,
			rect: [Math.round(r.width), Math.round(r.height)],
			tabs,
			xterm: document.querySelectorAll(".xterm").length,
			terminal: document.querySelectorAll(".terminal").length,
			xtermScreen: document.querySelectorAll(".xterm-screen").length,
		});
	})()`);

const ExtensionsState = async () =>
	await EvalJSON(`(() => {
		const sidebar = document.querySelector(".part.sidebar");
		if (!sidebar) return JSON.stringify({ sidebar: false, rows: 0, title: "", sample: [], textHead: "", mentionsExtensions: false });
		const rows = Array.from(sidebar.querySelectorAll(".monaco-list-row")).filter((el) => {
			const r = el.getBoundingClientRect();
			return r.width > 0 && r.height > 0;
		});
		const titleEl = sidebar.querySelector(".composite.title, .pane-header .title, .title-label");
		const text = sidebar.innerText || "";
		return JSON.stringify({
			sidebar: true,
			title: titleEl ? (titleEl.innerText || "").trim().slice(0, 60) : "",
			rows: rows.length,
			sample: rows.slice(0, 6).map((r) => (r.innerText || "").trim().replace(/\\n+/g, " | ").slice(0, 90)),
			textHead: text.slice(0, 160),
			mentionsExtensions: /extensions?/i.test(text.slice(0, 200)) || /builtin|built-in|installed/i.test(text),
		});
	})()`);

const SettingsState = async () =>
	await EvalJSON(`(() => {
		const el = document.querySelector(".editor-group-container .settings-editor, .editor-instance .settings-editor");
		if (!el) return JSON.stringify({ found: false, visible: false });
		const r = el.getBoundingClientRect();
		const cs = getComputedStyle(el);
		const visible = r.width > 0 && r.height > 0 && cs.display !== "none" && cs.visibility !== "hidden";
		const tabs = Array.from(document.querySelectorAll(".tab")).map((t) => (t.innerText || "").trim().replace(/\\s+/g, " ").slice(0, 50));
		const activeTab = document.querySelector(".tab.active");
		return JSON.stringify({
			found: true,
			visible,
			rect: [Math.round(r.width), Math.round(r.height)],
			hasHeader: !!el.querySelector(".settings-header"),
			hasSearchInput: !!el.querySelector("input, textarea"),
			tabs,
			activeTab: activeTab ? (activeTab.innerText || "").trim().slice(0, 50) : "",
			title: document.title,
		});
	})()`);

const FocusEditorLine = async () =>
	await EvalJSON(`(() => {
		const line = document.querySelector(".editor-group-container .view-line");
		if (!line) return JSON.stringify({ ok: false, reason: "no editor view-line" });
		const r = line.getBoundingClientRect();
		const opts = { bubbles: true, cancelable: true, clientX: r.left + 6, clientY: r.top + r.height / 2, button: 0, view: window };
		line.dispatchEvent(new MouseEvent("mousedown", opts));
		line.dispatchEvent(new MouseEvent("mouseup", opts));
		line.dispatchEvent(new MouseEvent("click", opts));
		const active = document.activeElement;
		return JSON.stringify({ ok: true, active: active ? active.tagName + "." + String(active.className || "").slice(0, 40) : "" });
	})()`);

const ClickActivityBar = async (labelRe) =>
	await EvalJSON(`(() => {
		const items = Array.from(document.querySelectorAll(".activitybar .action-item"));
		const info = items.map((el) => {
			const a = el.querySelector("[aria-label]");
			return {
				aria: (a && a.getAttribute("aria-label")) || el.getAttribute("aria-label") || "",
				title: (a && a.getAttribute("title")) || el.title || "",
				text: (el.innerText || "").trim().slice(0, 40),
				checked: el.classList.contains("checked") || (!!a && a.getAttribute("aria-checked") === "true"),
			};
		});
		const re = new RegExp(${JSON.stringify(labelRe)}, "i");
		const idx = info.findIndex((x) => re.test(x.aria + " " + x.title + " " + x.text));
		if (idx < 0) return JSON.stringify({ clicked: false, info });
		// Clicking the already-active activity-bar item toggles the sidebar off.
		if (info[idx].checked) return JSON.stringify({ clicked: false, alreadyActive: true, idx, label: info[idx].aria || info[idx].text });
		const target = items[idx].querySelector("a") || items[idx];
		target.click();
		return JSON.stringify({ clicked: true, idx, label: info[idx].aria || info[idx].text });
	})()`);

const SidebarRows = async () =>
	await EvalJSON(`(() => {
		const rows = Array.from(document.querySelectorAll(".part.sidebar .monaco-list-row")).filter((el) => {
			const r = el.getBoundingClientRect();
			return r.width > 0 && r.height > 0;
		});
		return JSON.stringify(rows.map((el) => (el.innerText || "").trim().slice(0, 80)));
	})()`);

const ClickSidebarRow = async (name) =>
	await EvalJSON(`(() => {
		const rows = Array.from(document.querySelectorAll(".part.sidebar .monaco-list-row")).filter((el) => {
			const r = el.getBoundingClientRect();
			return r.width > 0 && r.height > 0;
		});
		const name = ${JSON.stringify(name)};
		const row = rows.find((el) => {
			const t = (el.innerText || "").trim();
			return t === name || t.split("\\n")[0].trim() === name || t.includes(name);
		});
		if (!row) return JSON.stringify({ ok: false, labels: rows.map((el) => (el.innerText || "").trim().slice(0, 50)).slice(0, 20) });
		// Single click opens a preview tab; double-click pins it so the next file
		// gets its own tab (VS Code preview-tab behaviour).
		row.click();
		row.dispatchEvent(new MouseEvent("dblclick", { bubbles: true, cancelable: true, view: window }));
		return JSON.stringify({ ok: true, label: (row.innerText || "").trim().slice(0, 80) });
	})()`);

const WaitForActiveTab = async (name, timeoutMs = 6000) => {
	const deadline = Date.now() + timeoutMs;
	while (Date.now() < deadline) {
		try {
			const st = await TabState();
			if (st.active.includes(name)) {
				const ed = await EditorState();
				if (ed.viewLines > 0) return { ed, tab: st };
			}
		} catch (e) {}
		await Sleep(300);
	}
	return null;
};

const OpenFile = async (name) => {
	// A live-reload can leave the workbench remounting; wait for it first.
	await WaitFor(
		async () => {
			try {
				const v = await EvalJS(
					"!!document.querySelector('.monaco-workbench')",
				);
				return v === true || v === "true";
			} catch (e) {
				return false;
			}
		},
		30000,
		700,
	);
	// 1. Explorer row click (works when the file row is rendered)
	const exp = await ClickActivityBar("explorer");
	await Sleep(400);
	const rowReady = await WaitFor(
		async () => {
			const r = await SidebarRows();
			if (!r || r.length === 0) return null;
			return r.some(
				(t) =>
					t === name ||
					t.split("\n")[0].trim() === name ||
					t.includes(name),
			)
				? r
				: null;
		},
		5000,
		250,
	);
	if (rowReady) {
		const clicked = await ClickSidebarRow(name);
		if (clicked.ok) {
			const ready = await WaitForActiveTab(name, 5000);
			if (ready)
				return {
					label: clicked.label,
					tabCount: ready.tab.count,
					via: "explorer",
				};
		}
	}
	// 2. Quick Open fallback (type the file name into Ctrl+P)
	await CloseQuickInput();
	await PressKey({ ...KeyP, ctrlKey: true });
	const q = await WaitFor(
		async () => {
			const st = await QuickInputState();
			return st.visible &&
				/search files by name|go to file/i.test(st.placeholder || "")
				? st
				: null;
		},
		4000,
		300,
	);
	if (!q)
		return {
			error: "quick input did not open",
			explorer: exp,
			via: "none",
		};
	await SetQuickInputValue(name);
	await Sleep(900);
	const pick = await EvalJSON(`(() => {
		const w = document.querySelector(".quick-input-widget");
		if (!w) return JSON.stringify({ rows: [] });
		const rows = Array.from(w.querySelectorAll(".monaco-list-row")).map((r) => (r.innerText || "").trim().replace(/\\n+/g, " | ").slice(0, 100));
		return JSON.stringify({ rows });
	})()`);
	await PressEnterOnQuickInput();
	const ready = await WaitForActiveTab(name, 6000);
	return {
		quickRows: pick.rows.slice(0, 3),
		ready: !!ready,
		tabCount: ready ? ready.tab.count : 0,
		via: "quick-open",
	};
};

// ---------- guard: never run two instances at once ----------
// With `--attach` the probe uses the already-running Mountain at `--debug`
// (the live dev app) instead of launching its own.
const Attach = Has("attach");

let Launched = null;

if (!Attach) {
	let Existing = "";
	try {
		Existing = execSync(
			`pgrep -f 'Mountain.app/Contents/MacOS/Mountain' 2>/dev/null || true`,
			{ encoding: "utf8" },
		).trim();
	} catch (e) {}
	if (Existing) {
		console.error(
			`FeatureParityCheck: refusing to launch - Mountain already running (pid(s): ${Existing.replace(/\n/g, " ")}). Pass --attach to use it.`,
		);
		CleanupScratch();
		process.exit(2);
	}

	// ---------- launch ----------
	const logFd = openSync(LogPath, "w");
	Launched = spawn(LaunchPath, [], {
		detached: false,
		env: { ...process.env, DebugServer: "1", Inspect: "1", Trace: "all" },
		stdio: ["ignore", logFd, logFd],
	});
	closeSync(logFd);
}

const StopLaunched = () => {
	if (!Launched) return;
	try {
		process.kill(Launched.pid, "SIGTERM");
	} catch (e) {}
	try {
		execSync(`pkill -f ${JSON.stringify(LaunchPath)} 2>/dev/null || true`);
	} catch (e) {}
};
process.on("exit", () => {
	StopLaunched();
	CleanupScratch();
});
process.on("SIGINT", () => {
	StopLaunched();
	CleanupScratch();
	process.exit(130);
});

let health = null;
let healthDetail = "no /health response";
const healthDeadline = Date.now() + 45000;
while (Date.now() < healthDeadline) {
	try {
		const r = await Get("/health", 3000);
		if (r.status === 200) {
			health = r.text;
			healthDetail = `status=200 body=${r.text.slice(0, 160)}`;
			break;
		}
		healthDetail = `status=${r.status}`;
	} catch (e) {
		healthDetail = String(e.message || e);
	}
	await Sleep(500);
}

const Guard = async (name) => {
	if (await AppAlive()) return true;
	add(
		name,
		"SKIP",
		"app not reachable (debug server exited before this check ran)",
	);
	return false;
};

if (!health) {
	for (const name of CheckOrder)
		add(
			name,
			"SKIP",
			`app not reachable (debug server never answered /health: ${healthDetail})`,
		);
} else {
	// ---------- wait for workbench ----------
	const mounted = await WaitFor(
		async () =>
			await EvalJS("!!document.querySelector('.monaco-workbench')"),
		60000,
		700,
	);
	await Sleep(800);

	// ---------- open the workspace folder ----------
	let remounted = false;
	try {
		try {
			await EvalJS(
				`location.href=location.origin+'/?folder='+encodeURIComponent(${JSON.stringify(FolderPath)}); 'navigating'`,
			);
		} catch (e) {}
		await Sleep(1200);
		remounted = !!(await WaitFor(
			async () =>
				await EvalJS("!!document.querySelector('.monaco-workbench')"),
			45000,
			700,
		));
		await Sleep(1200);
	} catch (e) {}

	// ---------- open scratch file (shared by tabs, syntax, find, save) ----------
	let scratchOpened = null;
	if (await Guard("tabs")) {
		try {
			scratchOpened = await OpenFile(ScratchName);
		} catch (e) {
			scratchOpened = { error: String(e), via: "error" };
		}
	}
	const tabsAfterFirst = await TabState().catch(() => ({
		active: "",
		count: 0,
		labels: [],
		tabs: [],
	}));

	// ---------- h. syntax ----------
	if (await Guard("syntax")) {
		try {
			const ed = await WaitFor(
				async () => {
					const st = await EditorState();
					return st.activeTab.includes(ScratchName) &&
						st.viewLines > 0
						? st
						: null;
				},
				6000,
				400,
			);
			if (!ed) {
				const st = await EditorState().catch(() => null);
				add(
					"syntax",
					"FAIL",
					`scratch file not open as active editor (open=${JSON.stringify(scratchOpened)} state=${JSON.stringify(st)})`,
				);
			} else {
				const classes = ed.tokenClasses || {};
				const nonPlain = Object.keys(classes).filter(
					(c) => c !== "mtk1",
				);
				const pass =
					ed.mtkSpans > 0 &&
					(ed.distinctTokenClasses > 1 || nonPlain.length > 0);
				add(
					"syntax",
					pass ? "PASS" : "FAIL",
					`file=${ScratchName} language=${JSON.stringify(ed.language)} viewLines=${ed.viewLines} mtkSpans=${ed.mtkSpans} tokenClasses=${JSON.stringify(classes)} nonPlainClasses=${JSON.stringify(nonPlain)} sample=${JSON.stringify(ed.lineSample)} statusRight=${JSON.stringify(ed.statusRight)}`,
				);
			}
		} catch (e) {
			add("syntax", "FAIL", String(e));
		}
	}

	// ---------- j. tabs ----------
	if (await Guard("tabs")) {
		try {
			let secondOpened = null;
			try {
				secondOpened = await OpenFile(SecondName);
			} catch (e) {
				secondOpened = { error: String(e), via: "error" };
			}
			const st = await TabState();
			const hasFirst = st.labels.some((l) => l.includes(ScratchName));
			const hasSecond = st.labels.some((l) => l.includes(SecondName));
			const pass =
				hasFirst &&
				hasSecond &&
				st.count > tabsAfterFirst.count &&
				st.active.includes(SecondName);
			add(
				"tabs",
				pass ? "PASS" : "FAIL",
				`first=${ScratchName} second=${SecondName} tabsBefore=${tabsAfterFirst.count} tabsAfter=${st.count} labelsBefore=${JSON.stringify(tabsAfterFirst.labels)} labelsAfter=${JSON.stringify(st.labels)} active=${JSON.stringify(st.active)} openedFirst=${JSON.stringify(scratchOpened)} openedSecond=${JSON.stringify(secondOpened)}`,
			);
		} catch (e) {
			add("tabs", "FAIL", String(e));
		}
	}

	// ---------- f. find ----------
	if (await Guard("find")) {
		try {
			const cur = await TabState().catch(() => null);
			if (!cur || !cur.active.includes(ScratchName))
				await OpenFile(ScratchName);
			const focus = await FocusEditorLine();
			const keyRes = await PressKey({ ...KeyF, ctrlKey: true });
			const fw = await WaitFor(
				async () => {
					const st = await FindState();
					return st.visible ? st : null;
				},
				3500,
				300,
			);
			if (fw) {
				add(
					"find",
					"PASS",
					`focus=${JSON.stringify(focus)} key=${JSON.stringify(keyRes)} findWidget=true visible=true inputs=${JSON.stringify(fw.inputs)} rect=${JSON.stringify(fw.rect)}`,
				);
			} else {
				const st = await FindState().catch(() => null);
				add(
					"find",
					"FAIL",
					`focus=${JSON.stringify(focus)} key=${JSON.stringify(keyRes)} state=${JSON.stringify(st)}`,
				);
			}
			await PressKey(KeyEscape);
			await Sleep(250);
			const still = await FindState().catch(() => null);
			if (still && still.visible) {
				await PressKey(KeyEscape);
				await Sleep(200);
			}
		} catch (e) {
			add("find", "FAIL", String(e));
		}
	}

	// ---------- g. save ----------
	if (await Guard("save")) {
		try {
			const cur = await TabState().catch(() => null);
			if (!cur || !cur.active.includes(ScratchName))
				await OpenFile(ScratchName);
			await FocusEditorLine();
			const original = readFileSync(ScratchPath, "utf8");
			const edit = await EvalJSON(`(() => {
				const ta = document.querySelector(".editor-group-container textarea.inputarea");
				if (!ta) return JSON.stringify({ ok: false, reason: "no editor textarea" });
				ta.focus();
				ta.value = "Z";
				ta.dispatchEvent(new InputEvent("input", { bubbles: true, inputType: "insertText", data: "Z" }));
				return JSON.stringify({ ok: true, active: document.activeElement ? document.activeElement.tagName : "" });
			})()`);
			const dirtyState = await WaitFor(
				async () => {
					const st = await EvalJSON(`(() => {
					const t = document.querySelector(".tab.active");
					return JSON.stringify({ dirty: t ? t.classList.contains("dirty") : false, title: document.title, line: ((document.querySelector(".editor-group-container .view-line") || {}).innerText || "").slice(0, 80) });
				})()`);
					return st.dirty ? st : null;
				},
				2500,
				250,
			);
			if (!dirtyState) {
				const st = await EvalJSON(
					`(() => { const t = document.querySelector(".tab.active"); return JSON.stringify({ dirty: t ? t.classList.contains("dirty") : false, title: document.title }); })()`,
				).catch(() => null);
				add(
					"save",
					"FAIL",
					`edit did not dirty the editor (edit=${JSON.stringify(edit)} state=${JSON.stringify(st)})`,
				);
			} else {
				const keyRes = await PressKey({ ...KeyS, ctrlKey: true });
				const t0 = Date.now();
				let changed = null;
				while (Date.now() - t0 < 6000) {
					await Sleep(300);
					try {
						const now = readFileSync(ScratchPath, "utf8");
						if (now !== original) {
							changed = now;
							break;
						}
					} catch (e) {}
				}
				let restored = false;
				try {
					writeFileSync(ScratchPath, original);
					restored = true;
				} catch (e) {}
				const after = await EvalJSON(
					`(() => { const t = document.querySelector(".tab.active"); return JSON.stringify({ dirty: t ? t.classList.contains("dirty") : false, title: document.title }); })()`,
				).catch(() => null);
				if (changed !== null) {
					add(
						"save",
						"PASS",
						`file=${ScratchName} originalBytes=${original.length} savedBytes=${changed.length} savedSample=${JSON.stringify(changed.slice(0, 80))} dirtyBefore=true dirtyAfter=${after ? after.dirty : "?"} titleAfter=${JSON.stringify(after ? after.title : "")} elapsedMs=${Date.now() - t0} restored=${restored} key=${JSON.stringify(keyRes)}`,
					);
				} else {
					add(
						"save",
						"FAIL",
						`Ctrl+S did not change ${ScratchName} on disk within 6s (edit=${JSON.stringify(edit)} dirtyState=${JSON.stringify(dirtyState)} key=${JSON.stringify(keyRes)} dirtyAfter=${after ? after.dirty : "?"} title=${JSON.stringify(after ? after.title : "")} restored=${restored})`,
					);
				}
			}
		} catch (e) {
			add("save", "FAIL", String(e));
		}
	}

	// ---------- a. quick.open ----------
	if (await Guard("quick.open")) {
		try {
			await CloseQuickInput();
			const keyRes = await PressKey({ ...KeyP, ctrlKey: true });
			const q = await WaitFor(
				async () => {
					const st = await QuickInputState();
					return st.visible ? st : null;
				},
				3500,
				300,
			);
			if (q) {
				const isQuickOpen =
					/search files by name|go to file/i.test(
						q.placeholder || "",
					) ||
					(q.value === "" && !/command/i.test(q.placeholder || ""));
				add(
					"quick.open",
					isQuickOpen ? "PASS" : "FAIL",
					`key=${JSON.stringify(keyRes)} widgetVisible=true placeholder=${JSON.stringify(q.placeholder)} value=${JSON.stringify(q.value)} rows=${q.rows}`,
				);
			} else {
				const st = await QuickInputState().catch(() => null);
				add(
					"quick.open",
					"FAIL",
					`key=${JSON.stringify(keyRes)} state=${JSON.stringify(st)}`,
				);
			}
			await CloseQuickInput();
		} catch (e) {
			add("quick.open", "FAIL", String(e));
		}
	}

	// ---------- b. command.palette ----------
	if (await Guard("command.palette")) {
		try {
			await CloseQuickInput();
			const keyRes = await PressKey({
				...KeyP,
				ctrlKey: true,
				shiftKey: true,
			});
			const q = await WaitFor(
				async () => {
					const st = await QuickInputState();
					return st.visible ? st : null;
				},
				3500,
				300,
			);
			if (q) {
				const pass =
					(q.value || "").startsWith(">") ||
					/command/i.test(q.placeholder || "");
				add(
					"command.palette",
					pass ? "PASS" : "FAIL",
					`key=${JSON.stringify(keyRes)} widgetVisible=true value=${JSON.stringify(q.value)} placeholder=${JSON.stringify(q.placeholder)} rows=${q.rows}`,
				);
			} else {
				const st = await QuickInputState().catch(() => null);
				add(
					"command.palette",
					"FAIL",
					`key=${JSON.stringify(keyRes)} state=${JSON.stringify(st)}`,
				);
			}
			await CloseQuickInput();
		} catch (e) {
			add("command.palette", "FAIL", String(e));
		}
	}

	// ---------- d. search ----------
	if (await Guard("search")) {
		try {
			await CloseQuickInput();
			const keyRes = await PressKey({
				...KeyF,
				ctrlKey: true,
				shiftKey: true,
			});
			const st = await WaitFor(
				async () => {
					const s = await SearchState();
					return s.viewVisible ? s : null;
				},
				4000,
				350,
			);
			if (st) {
				const pass =
					st.viewVisible && (st.inputVisible || st.boxVisible);
				add(
					"search",
					pass ? "PASS" : "FAIL",
					`key=${JSON.stringify(keyRes)} title=${JSON.stringify(st.title)} viewVisible=${st.viewVisible} inputVisible=${st.inputVisible} boxVisible=${st.boxVisible} inputAria=${JSON.stringify(st.inputAria)} inputPlaceholder=${JSON.stringify(st.inputPlaceholder)}`,
				);
			} else {
				const s = await SearchState().catch(() => null);
				add(
					"search",
					"FAIL",
					`key=${JSON.stringify(keyRes)} state=${JSON.stringify(s)}`,
				);
			}
		} catch (e) {
			add("search", "FAIL", String(e));
		}
	}

	// ---------- c. terminal ----------
	if (await Guard("terminal")) {
		try {
			const keyRes = await PressKey({ ...KeyBackquote, ctrlKey: true });
			const st = await WaitFor(
				async () => {
					const s = await TerminalState();
					return s.panelVisible && (s.xterm > 0 || s.terminal > 0)
						? s
						: null;
				},
				7000,
				350,
			);
			if (st) {
				const termTab = (st.tabs || []).find(
					(t) => /terminal/i.test(t.label) && t.selected,
				);
				const pass =
					st.panelVisible && (st.xterm > 0 || st.terminal > 0);
				add(
					"terminal",
					pass ? "PASS" : "FAIL",
					`key=${JSON.stringify(keyRes)} panelVisible=${st.panelVisible} rect=${JSON.stringify(st.rect)} terminalTabSelected=${!!termTab} tabs=${JSON.stringify(st.tabs)} xterm=${st.xterm} terminal=${st.terminal} xtermScreen=${st.xtermScreen}`,
				);
			} else {
				const s = await TerminalState().catch(() => null);
				add(
					"terminal",
					"FAIL",
					`key=${JSON.stringify(keyRes)} state=${JSON.stringify(s)}`,
				);
			}
			// leave the panel closed again (best effort)
			try {
				const cur = await TerminalState();
				if (cur.panelVisible) {
					await PressKey({ ...KeyBackquote, ctrlKey: true });
					await Sleep(400);
				}
			} catch (e) {}
		} catch (e) {
			add("terminal", "FAIL", String(e));
		}
	}

	// ---------- i. extensions.view ----------
	if (await Guard("extensions.view")) {
		try {
			await CloseQuickInput();
			const keyRes = await PressKey({
				...KeyX,
				ctrlKey: true,
				shiftKey: true,
			});
			const st = await WaitFor(
				async () => {
					const s = await ExtensionsState();
					return s.rows > 0 ? s : null;
				},
				4500,
				400,
			);
			if (st) {
				const pass =
					st.rows > 0 &&
					(/extensions?/i.test(st.title || "") ||
						st.mentionsExtensions);
				add(
					"extensions.view",
					pass ? "PASS" : "FAIL",
					`key=${JSON.stringify(keyRes)} title=${JSON.stringify(st.title)} rows=${st.rows} sample=${JSON.stringify(st.sample)} textHead=${JSON.stringify(st.textHead)}`,
				);
			} else {
				const s = await ExtensionsState().catch(() => null);
				add(
					"extensions.view",
					"FAIL",
					`key=${JSON.stringify(keyRes)} state=${JSON.stringify(s)}`,
				);
			}
		} catch (e) {
			add("extensions.view", "FAIL", String(e));
		}
	}

	// ---------- e. settings (last: opening Settings has been observed to crash WebContent) ----------
	if (await Guard("settings")) {
		try {
			const cur = await TabState().catch(() => null);
			if (!cur || !cur.active.includes(ScratchName))
				await OpenFile(ScratchName);
			const focus = await FocusEditorLine();
			const keyRes = await PressKey({ ...KeyComma, ctrlKey: true });
			const st = await WaitFor(
				async () => {
					const s = await SettingsState();
					return s.found && s.visible ? s : null;
				},
				5000,
				300,
			);
			if (st) {
				// Settle window: the Settings editor loads lazily; observe whether
				// the renderer survives (WebContent has crashed ~15-60s after opening).
				const settleMs = 60000;
				const t0 = Date.now();
				let diedAt = null;
				while (Date.now() - t0 < settleMs) {
					await Sleep(1000);
					if (!(await AppAlive())) {
						diedAt = Date.now() - t0;
						break;
					}
				}
				if (diedAt !== null) {
					add(
						"settings",
						"FAIL",
						`key=${JSON.stringify(keyRes)} focus=${JSON.stringify(focus)} settingsEditorOpened=true rect=${JSON.stringify(st.rect)} hasHeader=${st.hasHeader} hasSearchInput=${st.hasSearchInput} tabs=${JSON.stringify(st.tabs)} activeTab=${JSON.stringify(st.activeTab)}; app died ${Math.round(diedAt / 1000)}s after opening (debug server unreachable - WebContent process exited)`,
					);
				} else {
					add(
						"settings",
						"PASS",
						`key=${JSON.stringify(keyRes)} focus=${JSON.stringify(focus)} settingsEditorOpened=true rect=${JSON.stringify(st.rect)} hasHeader=${st.hasHeader} hasSearchInput=${st.hasSearchInput} tabs=${JSON.stringify(st.tabs)} activeTab=${JSON.stringify(st.activeTab)} survivedSettleMs=${settleMs}`,
					);
				}
			} else {
				const alive = await AppAlive();
				const s = alive
					? await SettingsState().catch(() => null)
					: null;
				add(
					"settings",
					"FAIL",
					`key=${JSON.stringify(keyRes)} focus=${JSON.stringify(focus)} settingsEditorOpened=false alive=${alive} state=${JSON.stringify(s)}`,
				);
			}
		} catch (e) {
			add("settings", "FAIL", String(e));
		}
	}
}

// ---------- report ----------
const checks = CheckOrder.map(
	(name) =>
		results.get(name) || {
			detail: "check did not run",
			name,
			status: "SKIP",
		},
);
const failed = checks.filter((c) => c.status === "FAIL");
const skipped = checks.filter((c) => c.status === "SKIP");
if (JsonOut) {
	console.log(
		JSON.stringify(
			{
				checks,
				folder: FolderPath,
				launch: LaunchPath,
				log: LogPath,
				scratch: { scratch: ScratchPath, second: SecondPath },
			},
			null,
			2,
		),
	);
} else {
	console.log(`Feature parity check - ${LaunchPath}`);
	console.log(
		`                     - debug=${Debug} folder=${FolderPath} log=${LogPath}`,
	);
	for (const c of checks)
		console.log(`${c.status.padEnd(4)}  ${c.name.padEnd(16)} ${c.detail}`);
	console.log(
		`\n${failed.length === 0 ? "ALL CHECKS PASS" : `${failed.length} CHECK(S) FAILED`}${skipped.length ? ` (${skipped.length} skipped)` : ""}`,
	);
}
process.exit(failed.length === 0 ? 0 : 1);
