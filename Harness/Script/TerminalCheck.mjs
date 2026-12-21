#!/usr/bin/env node
// TerminalCheck.mjs - focused probe: open the Terminal panel and report what happens.
import { execSync, spawn } from "node:child_process";
import { closeSync, openSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, isAbsolute, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const Arg = (n, d) => {
	const i = process.argv.indexOf(`--${n}`);
	return i >= 0 &&
		process.argv[i + 1] &&
		!process.argv[i + 1].startsWith("--")
		? process.argv[i + 1]
		: d;
};
const Has = (n) => process.argv.includes(`--${n}`);
const ScriptDir = dirname(fileURLToPath(import.meta.url));
const RepoRoot = resolve(ScriptDir, "../../../..");
const Port = Number(Arg("port", "9933"));
const Debug = `http://127.0.0.1:${Port}`;
const LaunchArg = Arg("launch", "");
const LaunchPath = LaunchArg
	? isAbsolute(LaunchArg)
		? LaunchArg
		: resolve(RepoRoot, LaunchArg)
	: resolve(
			RepoRoot,
			"Target/debug/bundle/macos/Mountain.app/Contents/MacOS/Mountain",
		);
const LogPath = Arg("log", join(tmpdir(), `terminal-check-${Date.now()}.log`));
const JsonOut = Has("json");
const Sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const checks = [];
const add = (name, status, detail) =>
	checks.push({ detail: detail || "", name, status });
const Get = async (p, t = 8000) => {
	const r = await fetch(`${Debug}${p}`, { signal: AbortSignal.timeout(t) });
	return { status: r.status, text: await r.text() };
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
const WaitFor = async (fn, ms, iv = 400) => {
	const d = Date.now() + ms;
	let last;
	while (Date.now() < d) {
		try {
			last = await fn();
			if (last) return last;
		} catch (e) {
			last = undefined;
		}
		await Sleep(iv);
	}
	return last;
};

// guard: refuse if another Mountain is running (unless --concurrent with a non-default port)
let existing = "";
try {
	existing = execSync(
		`pgrep -f 'Mountain.app/Contents/MacOS/Mountain' 2>/dev/null || true`,
		{ encoding: "utf8" },
	).trim();
} catch (e) {}
if (existing && !(Has("concurrent") && Port !== 9933)) {
	console.error(
		`TerminalCheck: refusing to launch - Mountain already running (pid(s): ${existing.replace(/\n/g, " ")}). Use --concurrent --port <other>.`,
	);
	process.exit(2);
}

const logFd = openSync(LogPath, "w");
const Launched = spawn(LaunchPath, [], {
	detached: false,
	env: {
		...process.env,
		DebugServer: "1",
		Inspect: "1",
		Trace: "all",
		DebugServerPortMountain: String(Port),
	},
	stdio: ["ignore", logFd, logFd],
});
closeSync(logFd);
const Stop = () => {
	try {
		process.kill(Launched.pid, "SIGTERM");
	} catch (e) {}
	try {
		execSync(`pkill -f ${JSON.stringify(LaunchPath)} 2>/dev/null || true`);
	} catch (e) {}
};
process.on("exit", Stop);
process.on("SIGINT", () => {
	Stop();
	process.exit(130);
});

let health = null;
const hd = Date.now() + 45000;
while (Date.now() < hd) {
	try {
		const r = await Get("/health", 3000);
		if (r.status === 200) {
			health = r.text;
			break;
		}
	} catch (e) {}
	await Sleep(400);
}
const drainConsole = async () => {
	try {
		const outer = JSON.parse((await Get("/console")).text);
		let logs = outer.logs;
		if (typeof logs === "string") logs = JSON.parse(logs || "[]");
		if (!Array.isArray(logs)) logs = Array.isArray(outer) ? outer : [];
		return logs;
	} catch (e) {
		return [];
	}
};

if (!health) {
	add(
		"launch.health",
		"FAIL",
		`debug server never answered /health on ${Debug}`,
	);
} else {
	const mounted = await WaitFor(
		async () =>
			await EvalJS(`!!document.querySelector('.monaco-workbench')`),
		30000,
		600,
	);
	await Sleep(1200);
	const bootConsole = await drainConsole();
	const bootErrors = bootConsole.filter(
		(e) => String(e.level || "").toLowerCase() === "error",
	);
	add(
		"workbench.ready",
		mounted ? "PASS" : "FAIL",
		`mounted=${!!mounted} bootConsole=${bootConsole.length} bootErrors=${bootErrors.length}`,
	);

	// 1. View menu -> Terminal item
	let menuInfo = {};
	try {
		menuInfo = await EvalJSON(`(() => {
      const buttons = Array.from(document.querySelectorAll('.menubar-menu-button'));
      const labels = buttons.map((b) => (b.getAttribute('aria-label') || b.innerText || '').trim());
      const view = buttons.find((b) => /^view$/i.test((b.getAttribute('aria-label') || b.innerText || '').trim()));
      if (view) view.click();
      return JSON.stringify({ clicked: !!view, labels });
    })()`);
		await Sleep(700);
		const menuState = await EvalJSON(`(() => {
      const items = Array.from(document.querySelectorAll('.monaco-menu .action-item, .monaco-menu .monaco-action-bar .action-item'));
      const labels = items.map((el) => (el.innerText || el.getAttribute('aria-label') || '').trim().slice(0, 60));
      const term = items.find((el) => /terminal/i.test(el.innerText || el.getAttribute('aria-label') || ''));
      if (term) term.click();
      return JSON.stringify({ items: items.length, labels: labels.slice(0, 40), clickedItem: term ? (term.innerText || term.getAttribute('aria-label') || '').trim().slice(0, 60) : null });
    })()`);
		add(
			"terminal.menu",
			menuState.clickedItem ? "PASS" : "FAIL",
			`viewMenu=${menuInfo.clicked} menus=${menuState.items} clicked=${JSON.stringify(menuState.clickedItem)} labels=${JSON.stringify(menuState.labels)}`,
		);
	} catch (e) {
		add("terminal.menu", "FAIL", String(e));
	}

	// 2. panel + xterm appear
	const appeared = await WaitFor(
		async () => {
			const v = await EvalJSON(`(() => {
      const p = document.querySelector('.part.panel');
      const pr = p ? p.getBoundingClientRect() : null;
      return JSON.stringify({ panel: !!p, visible: !!p && pr.width > 0 && pr.height > 0 && getComputedStyle(p).display !== 'none', h: pr ? pr.height : 0, xterm: document.querySelectorAll('.xterm').length, terminal: document.querySelectorAll('.terminal').length });
    })()`);
			return v.visible && (v.xterm > 0 || v.terminal > 0) ? v : null;
		},
		10000,
		500,
	);
	add(
		"terminal.panel",
		appeared ? "PASS" : "FAIL",
		JSON.stringify(
			appeared ||
				(await EvalJSON(
					`(() => { const p = document.querySelector('.part.panel'); const r = p ? p.getBoundingClientRect() : null; return JSON.stringify({ panel: !!p, visible: !!p && r.height > 0, h: r ? r.height : 0, xterm: document.querySelectorAll('.xterm').length, terminal: document.querySelectorAll('.terminal').length }); })()`,
				)),
		),
	);

	await Sleep(3000);
	let dom = {};
	try {
		dom = await EvalJSON(`(() => {
      const p = document.querySelector('.part.panel');
      const x = document.querySelector('.xterm');
      const screen = x ? x.querySelector('.xterm-screen') : null;
      const rows = x ? x.querySelector('.xterm-rows') : null;
      const ta = x ? x.querySelector('.xterm-helper-textarea') : null;
      const canvases = x ? x.querySelectorAll('canvas').length : 0;
      const tabs = p ? Array.from(p.querySelectorAll('.tab, .monaco-list-row, .title-label, .action-label')).map((e) => (e.innerText || e.getAttribute('aria-label') || '').trim()).filter(Boolean).slice(0, 20) : [];
      return JSON.stringify({
        panelText: p ? (p.innerText || '').slice(0, 300) : null,
        tabs,
        xterm: !!x,
        screenChildren: screen ? Array.from(screen.children).map((c) => c.tagName + '.' + (typeof c.className === 'string' ? c.className : '')).slice(0, 20) : [],
        rows: rows ? (rows.innerText || '').length : 0,
        rowsText: rows ? (rows.innerText || '').slice(0, 200) : '',
        canvases,
        aria: ta ? (ta.getAttribute('aria-label') || '').slice(0, 120) : null,
        celServices: typeof globalThis.__CEL_SERVICES__,
        terminalService: !!(globalThis.__CEL_SERVICES__ && globalThis.__CEL_SERVICES__.Terminal),
        workbenchGlobal: typeof globalThis.__workbench__,
      });
    })()`);
	} catch (e) {
		dom = { error: String(e) };
	}
	const rendered =
		dom.xterm && (dom.rows > 0 || dom.canvases > 0 || dom.aria);
	add(
		"terminal.xterm",
		rendered ? "PASS" : "FAIL",
		`xterm=${dom.xterm} rowsChars=${dom.rows} canvases=${dom.canvases} aria=${JSON.stringify(dom.aria)} screenChildren=${JSON.stringify(dom.screenChildren)} tabs=${JSON.stringify(dom.tabs)} celServices=${dom.celServices} terminalService=${dom.terminalService}`,
	);
	add(
		"terminal.output",
		dom.rows > 0 ? "PASS" : "FAIL",
		`domRowsChars=${dom.rows} rowsText=${JSON.stringify(dom.rowsText)} canvases=${dom.canvases}`,
	);

	const afterConsole = await drainConsole();
	const errors = afterConsole.filter(
		(e) => String(e.level || "").toLowerCase() === "error",
	);
	const errSummary = errors.map((e) =>
		(e.messages || []).join(" ").slice(0, 400),
	);
	add(
		"console.terminal",
		errors.length === 0 ? "PASS" : "FAIL",
		`errors=${errors.length} of ${afterConsole.length} logs; unique=${JSON.stringify([...new Set(errSummary)].slice(0, 8))}`,
	);

	let logText = "";
	try {
		logText = readFileSync(LogPath, "utf8");
	} catch (e) {}
	const terminalLines = logText
		.split("\n")
		.filter((l) =>
			/localPty:|TerminalProvider|terminal\/data|terminal\/create|sky:\/\/terminal|\[DEV:TERMINAL\]|terminal:/.test(
				l,
			),
		)
		.map((l) => l.slice(0, 220));
	const hasCreate = /localPty:createProcess ok=true/.test(logText);
	const hasSpawn = /localPty:spawn OK/.test(logText);
	const hasStart = /localPty:start ok=true/.test(logText);
	const hasResize = /localPty:resize/.test(logText);
	const hasInput = /localPty:input|localPty:processBinary/.test(logText);
	add(
		"pty.channel",
		hasCreate && hasSpawn ? "PASS" : "FAIL",
		`createProcessOk=${hasCreate} spawnOk=${hasSpawn} startOk=${hasStart} resize=${hasResize} input=${hasInput} log=${LogPath}`,
	);
	if (JsonOut)
		console.log(
			JSON.stringify(
				{
					checks,
					dom,
					log: LogPath,
					terminalLines: terminalLines.slice(0, 40),
				},
				null,
				2,
			),
		);
}

const failed = checks.filter((c) => c.status === "FAIL");
if (!JsonOut) {
	console.log(`Terminal check - ${LaunchPath}`);
	console.log(`               - debug=${Debug} log=${LogPath}`);
	for (const c of checks)
		console.log(`${c.status.padEnd(4)}  ${c.name.padEnd(18)} ${c.detail}`);
	console.log(
		`\n${failed.length === 0 ? "ALL CHECKS PASS" : `${failed.length} CHECK(S) FAILED`}`,
	);
}
Stop();
process.exit(failed.length === 0 ? 0 : 1);
