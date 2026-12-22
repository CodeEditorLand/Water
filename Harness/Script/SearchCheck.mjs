#!/usr/bin/env node
// Script/SearchCheck.mjs - behavioural probe of the Search view (Ctrl+Shift+F).
//
// Launches the Mountain app with the debug facility (or attaches with --debug
// to an already running instance), navigates to ?folder=<fixture>, opens the
// Search view, types a query, presses Enter and reports whether results
// render. Mirrors BehaviorCheck.mjs's /eval protocol.
//
// Usage: node SearchCheck.mjs [--launch <binary>] [--debug http://127.0.0.1:9933]
//        [--folder <dir>] [--query needle] [--attach] [--json]
import { execSync, spawn } from "node:child_process";
import { closeSync, openSync } from "node:fs";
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
const LogPath = Arg("log", join(tmpdir(), `search-check-${Date.now()}.log`));
const FolderPath = Arg("folder", RepoRoot);
const Query = Arg("query", "needle");
const Attach = Has("attach");
const JsonOut = Has("json");

const Sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const checks = [];
const add = (name, status, detail) =>
	checks.push({ detail: detail || "", name, status });

const Get = async (path, timeoutMs = 8000) => {
	const r = await fetch(`${Debug}${path}`, {
		signal: AbortSignal.timeout(timeoutMs),
	});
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
const WaitFor = async (fn, timeoutMs, intervalMs = 500) => {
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

let Launched = null;
let logFd = null;
if (!Attach) {
	let existing = "";
	try {
		existing = execSync(
			`pgrep -f 'Mountain.app/Contents/MacOS/Mountain' 2>/dev/null || true`,
			{ encoding: "utf8" },
		).trim();
	} catch (e) {}
	if (existing) {
		console.error(
			`SearchCheck: refusing to launch - Mountain already running (pid(s): ${existing.replace(/\n/g, " ")}). Pass --attach to use it.`,
		);
		process.exit(2);
	}
	logFd = openSync(LogPath, "w");
	Launched = spawn(LaunchPath, [], {
		detached: false,
		env: { ...process.env, DebugServer: "1", Inspect: "1", Trace: "all" },
		stdio: ["ignore", logFd, logFd],
	});
	closeSync(logFd);
	const Stop = () => {
		try {
			if (Launched) process.kill(Launched.pid, "SIGTERM");
		} catch (e) {}
	};
	process.on("exit", Stop);
	process.on("SIGINT", () => {
		Stop();
		process.exit(130);
	});
}

let health = null;
const healthDeadline = Date.now() + 45000;
while (Date.now() < healthDeadline) {
	try {
		const r = await Get("/health", 3000);
		if (r.status === 200) {
			health = r.text;
			break;
		}
	} catch (e) {}
	await Sleep(500);
}
if (!health) {
	add("app.health", "FAIL", "debug server never answered /health");
} else {
	add("app.health", "PASS", health.slice(0, 160));
	const mounted = await WaitFor(
		async () =>
			(await EvalJS(`!!document.querySelector('.monaco-workbench')`)) ===
				"true" ||
			(await EvalJS(`!!document.querySelector('.monaco-workbench')`)) ===
				true,
		30000,
		700,
	);
	add("workbench.ready", mounted ? "PASS" : "FAIL", `mounted=${!!mounted}`);
	await Sleep(800);

	// Navigate to the fixture folder so workspace search has a folder.
	if (FolderPath) {
		try {
			await EvalJS(
				`location.href=location.origin+'/?folder='+encodeURIComponent(${JSON.stringify(FolderPath)}); 'navigating'`,
			);
		} catch (e) {}
		await Sleep(1500);
		await WaitFor(
			async () =>
				(await EvalJS(
					`!!document.querySelector('.monaco-workbench')`,
				)) === "true",
			30000,
			700,
		);
		await Sleep(1200);
	}
	const title = await EvalJS(`document.title`);

	// Open the Search view (activity bar item labelled Search).
	const opened = await EvalJSON(`(() => {
		const items = Array.from(document.querySelectorAll('.activitybar .action-item'));
		const info = items.map((el) => (el.querySelector('[aria-label]')?.getAttribute('aria-label') || el.innerText || '').trim());
		const s = items.find((el) => /search/i.test((el.querySelector('[aria-label]')?.getAttribute('aria-label') || el.innerText || '')));
		if (!s) return JSON.stringify({ ok: false, info });
		(s.querySelector('a') || s).click();
		return JSON.stringify({ ok: true, info });
	})()`);
	const ReadView = async () =>
		await EvalJSON(`(() => {
		const v = document.querySelector('.part.sidebar .search-view, #workbench\\.view\\.search .search-view');
		const ta = document.querySelector('.part.sidebar .search-view textarea.input, #workbench\\.view\\.search textarea.input');
		const vis = ta ? (() => { const r = ta.getBoundingClientRect(); return r.width > 0 && r.height > 0; })() : false;
		return JSON.stringify({ view: !!v, input: !!ta, inputVisible: vis, text: (document.querySelector('.part.sidebar')?.innerText || '').slice(0, 200) });
	})()`);
	let view = await WaitFor(
		async () => {
			const Each = await ReadView();
			return Each.input ? Each : null;
		},
		15000,
		400,
	);
	if (!view) {
		// Clicking the active activity-bar item collapses the sidebar; re-click
		// to reopen, then wait for the lazily loaded view (the dev server
		// serves each module over HTTP, so the first open can take a few
		// seconds).
		try {
			await EvalJS(`(() => {
				const items = Array.from(document.querySelectorAll('.activitybar .action-item'));
				const s = items.find((el) => /search/i.test((el.querySelector('[aria-label]')?.getAttribute('aria-label') || el.innerText || '')));
				if (s) (s.querySelector('a') || s).click();
				return 'reclicked';
			})()`);
		} catch (e) {}
		view = await WaitFor(
			async () => {
				const Each = await ReadView();
				return Each.input ? Each : null;
			},
			15000,
			400,
		);
	}
	if (!view) view = await ReadView();
	add(
		"search.view",
		opened.ok && view.input ? "PASS" : "FAIL",
		`opened=${opened.ok} view=${view.view} input=${view.input} inputVisible=${view.inputVisible} title=${JSON.stringify(title)} sidebar=${JSON.stringify(view.text)}`,
	);

	// Type the query into the search input and press Enter.
	const typed = await EvalJSON(`(() => {
		const ta = document.querySelector('.part.sidebar .search-view textarea.input, #workbench\\.view\\.search textarea.input');
		if (!ta) return JSON.stringify({ ok: false });
		ta.focus();
		const proto = Object.getOwnPropertyDescriptor(window.HTMLTextAreaElement.prototype, 'value');
		proto.set.call(ta, ${JSON.stringify(Query)});
		ta.dispatchEvent(new Event('input', { bubbles: true }));
		ta.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', code: 'Enter', keyCode: 13, which: 13, bubbles: true, cancelable: true }));
		return JSON.stringify({ ok: true, value: ta.value });
	})()`);
	await Sleep(500);

	// Wait for results (rows) or an explicit no-results message.
	const res = await WaitFor(
		async () => {
			const v = await EvalJSON(`(() => {
			const sidebar = document.querySelector('.part.sidebar');
			const rows = sidebar ? Array.from(sidebar.querySelectorAll('.monaco-list-row')).filter((el) => { const r = el.getBoundingClientRect(); return r.width > 0 && r.height > 0; }) : [];
			const text = (sidebar && sidebar.innerText) || '';
			return JSON.stringify({ rows: rows.length, sample: rows.slice(0, 6).map((r) => (r.innerText || '').trim().slice(0, 80)), text: text.slice(0, 300) });
		})()`);
			return v.rows > 0 ? v : null;
		},
		12000,
		500,
	);
	let final = res;
	if (!final)
		final = await EvalJSON(`(() => {
		const sidebar = document.querySelector('.part.sidebar');
		const rows = sidebar ? Array.from(sidebar.querySelectorAll('.monaco-list-row')).filter((el) => { const r = el.getBoundingClientRect(); return r.width > 0 && r.height > 0; }) : [];
		const text = (sidebar && sidebar.innerText) || '';
		return JSON.stringify({ rows: rows.length, sample: rows.slice(0, 6).map((r) => (r.innerText || '').trim().slice(0, 80)), text: text.slice(0, 300) });
	})()`);
	add(
		"search.results",
		final.rows > 0 ? "PASS" : "FAIL",
		`typed=${typed.ok} value=${JSON.stringify(typed.value || "")} rows=${final.rows} sample=${JSON.stringify(final.sample)} sidebar=${JSON.stringify(final.text)}`,
	);
}
const failed = checks.filter((c) => c.status === "FAIL");
if (JsonOut)
	console.log(
		JSON.stringify(
			{ checks, folder: FolderPath, log: LogPath, query: Query },
			null,
			2,
		),
	);
else {
	for (const c of checks)
		console.log(`${c.status.padEnd(4)}  ${c.name.padEnd(18)} ${c.detail}`);
	console.log(
		failed.length === 0
			? "SEARCH CHECK PASS"
			: `${failed.length} SEARCH CHECK(S) FAILED`,
	);
}
process.exit(failed.length === 0 ? 0 : 1);
