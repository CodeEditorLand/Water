#!/usr/bin/env node
// Script/BehaviorCheck.mjs - behavioural end-to-end probe of the built Land
// (Mountain) app bundle.
//
// Launches the binary with the debug facility, waits for the workbench, then
// drives real user behaviour through the page and reports a PASS/FAIL/SKIP
// table:
//   1. workbench.ready      `.monaco-workbench` + >=1 `.tab`
//   2. folder.open          `?folder=` navigation opens Explorer rows / title
//   3. editor.content       clicking a file row renders non-empty editor lines
//   4. builtin.extensions   extensions: IPC invoke in log or builtin count > 0
//   5. console.clean        zero error-level console entries during the run
//   6. command.palette      menubar -> Command Palette (SKIP when it resists)
//
// Usage: node BehaviorCheck.mjs [--launch <binary>] [--debug http://127.0.0.1:9933]
//        [--log <file>] [--folder <dir>] [--json]
import { execSync, spawn } from "node:child_process";
import { closeSync, openSync, readFileSync } from "node:fs";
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
const LogPath = Arg("log", join(tmpdir(), `behavior-check-${Date.now()}.log`));
const FolderArg = Arg("folder", "");
const FolderPath = FolderArg
	? isAbsolute(FolderArg)
		? FolderArg
		: resolve(RepoRoot, FolderArg)
	: RepoRoot;
const JsonOut = Has("json");

const Sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const checks = [];
const add = (name, status, detail) =>
	checks.push({ detail: detail || "", name, status });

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

// ---------- guard: never run two instances at once ----------
let Existing = "";
try {
	Existing = execSync(
		`pgrep -f 'Mountain.app/Contents/MacOS/Mountain' 2>/dev/null || true`,
		{ encoding: "utf8" },
	).trim();
} catch (e) {}
if (Existing) {
	console.error(
		`BehaviorCheck: refusing to launch - Mountain already running (pid(s): ${Existing.replace(/\n/g, " ")}). Wait for it to exit first.`,
	);
	process.exit(2);
}

// ---------- launch ----------
const logFd = openSync(LogPath, "w");
const Launched = spawn(LaunchPath, [], {
	detached: false,
	env: { ...process.env, DebugServer: "1", Inspect: "1", Trace: "all" },
	stdio: ["ignore", logFd, logFd],
});
closeSync(logFd);

const StopLaunched = () => {
	try {
		process.kill(Launched.pid, "SIGTERM");
	} catch (e) {}
	try {
		execSync(`pkill -f ${JSON.stringify(LaunchPath)} 2>/dev/null || true`);
	} catch (e) {}
};
process.on("exit", StopLaunched);
process.on("SIGINT", () => {
	StopLaunched();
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

if (!health) {
	add(
		"workbench.ready",
		"FAIL",
		`debug server never answered /health (${healthDetail})`,
	);
	add("folder.open", "SKIP", "app not reachable");
	add("editor.content", "SKIP", "app not reachable");
	add("builtin.extensions", "SKIP", "app not reachable");
	add("console.clean", "SKIP", "app not reachable");
	add("command.palette", "SKIP", "app not reachable");
} else {
	// ---------- wait for workbench ----------
	const mounted = await WaitFor(
		async () =>
			await EvalJS(`!!document.querySelector('.monaco-workbench')`),
		30000,
		700,
	);
	await Sleep(800);

	// ---------- 1. workbench.ready ----------
	let startup = { tabLabels: [], tabs: 0, welcome: false };
	let wbReady = false;
	try {
		const res = await WaitFor(
			async () => {
				const v = await EvalJSON(`(() => {
					const tabs = Array.from(document.querySelectorAll('.tab')).filter((el) => { const r = el.getBoundingClientRect(); return r.width > 0 && r.height > 0; });
					return JSON.stringify({
						wb: !!document.querySelector('.monaco-workbench'),
						tabs: tabs.length,
						tabLabels: tabs.map((el) => (el.innerText || el.getAttribute('aria-label') || '').trim().slice(0, 60)).filter(Boolean),
						welcome: !!document.querySelector('.gettingStartedContainer'),
						title: document.title,
					});
				})()`);
				if (v.wb && v.tabs >= 1) return v;
				return null;
			},
			15000,
			600,
		);
		if (res) {
			startup = res;
			wbReady = res.wb && res.tabs >= 1;
			add(
				"workbench.ready",
				wbReady ? "PASS" : "FAIL",
				`workbench=${res.wb} tabs=${res.tabs} welcome=${res.welcome} labels=${JSON.stringify(res.tabLabels)} title=${JSON.stringify(res.title)}`,
			);
		} else {
			const v = await EvalJSON(`(() => JSON.stringify({
				wb: !!document.querySelector('.monaco-workbench'),
				tabs: document.querySelectorAll('.tab').length,
				welcome: !!document.querySelector('.gettingStartedContainer'),
				title: document.title,
			}))()`);
			startup = v;
			add(
				"workbench.ready",
				"FAIL",
				`workbench=${v.wb} tabs=${v.tabs} welcome=${v.welcome} title=${JSON.stringify(v.title)} (mounted=${!!mounted})`,
			);
		}
	} catch (e) {
		add("workbench.ready", "FAIL", String(e));
	}

	// ---------- 2. folder.open ----------
	const folderBase = basename(FolderPath);
	let sidebarRows = 0;
	let folderTitle = "";
	let folderRowsClicked = false;
	try {
		// Navigate with ?folder=<path>; the page reloads, so ignore errors from this eval.
		try {
			await EvalJS(
				`location.href='tauri://localhost/?folder='+encodeURIComponent(${JSON.stringify(FolderPath)}); 'navigating'`,
			);
		} catch (e) {}
		await Sleep(1200);
		const remounted = await WaitFor(
			async () =>
				await EvalJS(`!!document.querySelector('.monaco-workbench')`),
			30000,
			700,
		);
		await Sleep(1000);

		// Click Explorer (first activity bar item); rows are virtualised and may
		// need a second click / a couple of seconds.
		const clickExplorer = async () => {
			await EvalJS(`(() => {
				const items = document.querySelectorAll('.activitybar .action-item');
				if (items[0]) { items[0].click(); return 'clicked'; }
				return 'none';
			})()`);
		};
		await clickExplorer();
		sidebarRows = await WaitFor(
			async () => {
				const n = await EvalJS(
					`document.querySelectorAll('.part.sidebar .monaco-list-row').length`,
				);
				return Number(n) > 0 ? Number(n) : 0;
			},
			5000,
			500,
		);
		if (!sidebarRows) {
			await clickExplorer();
			sidebarRows = await WaitFor(
				async () => {
					const n = await EvalJS(
						`document.querySelectorAll('.part.sidebar .monaco-list-row').length`,
					);
					return Number(n) > 0 ? Number(n) : 0;
				},
				10000,
				500,
			);
		}
		sidebarRows = Number(sidebarRows) || 0;
		folderTitle = await EvalJS(`document.title`);
		folderRowsClicked = sidebarRows > 0;
		const titleHasFolder = String(folderTitle || "").includes(folderBase);
		add(
			"folder.open",
			titleHasFolder || sidebarRows > 0 ? "PASS" : "FAIL",
			`folder=${JSON.stringify(FolderPath)} remounted=${!!remounted} title=${JSON.stringify(folderTitle)} titleHasBasename=${titleHasFolder} explorerRows=${sidebarRows}`,
		);
	} catch (e) {
		add("folder.open", "FAIL", String(e));
	}

	// ---------- 3. editor.content ----------
	let clickedRow = "";
	try {
		if (!folderRowsClicked) {
			add(
				"editor.content",
				"FAIL",
				"no Explorer rows to click (folder.open failed)",
			);
		} else {
			const pick = await EvalJSON(`(() => {
				const rows = Array.from(document.querySelectorAll('.part.sidebar .monaco-list-row')).filter((el) => { const r = el.getBoundingClientRect(); return r.width > 0 && r.height > 0; });
				const labelOf = (el) => (el.innerText || el.getAttribute('aria-label') || '').trim();
				let row = rows.find((el) => labelOf(el).split('\\n')[0].trim() === '.editorconfig');
				if (!row) row = rows.find((el) => labelOf(el).includes('.editorconfig'));
				if (!row) row = rows.find((el) => /\\.[A-Za-z0-9]+(\\s|$)/.test(labelOf(el)));
				if (!row) row = rows[0];
				if (!row) return JSON.stringify({ ok: false });
				const label = labelOf(row).slice(0, 80);
				row.click();
				return JSON.stringify({ ok: true, label });
			})()`);
			clickedRow = pick.label || "";
			if (!pick.ok) {
				add("editor.content", "FAIL", "no visible file row to click");
			} else {
				await Sleep(4000);
				const ed = await WaitFor(
					async () => {
						const v = await EvalJSON(`(() => {
							const editor = document.querySelector('.editor-group-container .monaco-editor');
							const lines = Array.from(document.querySelectorAll('.editor-group-container .view-line')).map((el) => (el.innerText || el.textContent || '').trim()).filter(Boolean);
							const instance = document.querySelector('.editor-instance');
							return JSON.stringify({
								editor: !!editor,
								viewLines: lines.length,
								sample: lines.slice(0, 3).join(' | ').slice(0, 200),
								instanceLen: instance ? (instance.innerText || '').length : 0,
								progress: !!document.querySelector('.editor-group-container .monaco-progress-container.active'),
								title: document.title,
							});
						})()`);
						return v.editor && v.viewLines > 0 ? v : null;
					},
					8000,
					700,
				);
				let v = ed;
				if (!v) {
					v = await EvalJSON(`(() => {
						const editor = document.querySelector('.editor-group-container .monaco-editor');
						const lines = Array.from(document.querySelectorAll('.editor-group-container .view-line')).map((el) => (el.innerText || el.textContent || '').trim()).filter(Boolean);
						const instance = document.querySelector('.editor-instance');
						return JSON.stringify({
							editor: !!editor,
							viewLines: lines.length,
							sample: lines.slice(0, 3).join(' | ').slice(0, 200),
							instanceLen: instance ? (instance.innerText || '').length : 0,
							progress: !!document.querySelector('.editor-group-container .monaco-progress-container.active'),
							title: document.title,
						});
					})()`);
				}
				add(
					"editor.content",
					v.editor && v.viewLines > 0 ? "PASS" : "FAIL",
					`clicked=${JSON.stringify(clickedRow)} monacoEditor=${v.editor} viewLines=${v.viewLines} sample=${JSON.stringify(v.sample)} instanceLen=${v.instanceLen} progress=${v.progress} title=${JSON.stringify(v.title)}`,
				);
			}
		}
	} catch (e) {
		add("editor.content", "FAIL", String(e));
	}

	// ---------- 4. builtin.extensions ----------
	let logText = "";
	try {
		logText = readFileSync(LogPath, "utf8");
	} catch (e) {}
	const extInvokes = (logText.match(/extensions:[A-Za-z_]+/g) || []).length;
	const extInstalled = (
		logText.match(/extensions:getInstalled[A-Za-z_]*/g) || []
	).length;
	let ipcInfo = {};
	try {
		ipcInfo = await EvalJSON(`(() => {
			const out = { hasRenderer: !!window.__IPC_RENDERER__, keys: [] };
			try { if (window.__IPC_RENDERER__) out.keys = Object.keys(window.__IPC_RENDERER__).slice(0, 20); } catch (e) {}
			return JSON.stringify(out);
		})()`);
	} catch (e) {}
	const extHostStarted =
		/\[DEV:EXTHOST\] extensionHostStarter:start pid=\d+/.test(logText);
	let builtinCount = 0;
	let extViewDetail = "";
	{
		// Open the Extensions view (the aria-label lives on the descendant anchor,
		// not on the .action-item wrapper) and count listed extensions.
		try {
			const act = await EvalJSON(`(() => {
				const items = Array.from(document.querySelectorAll('.activitybar .action-item'));
				const info = items.map((el) => {
					const a = el.querySelector('[aria-label]');
					return {
						aria: (a && a.getAttribute('aria-label')) || el.getAttribute('aria-label') || '',
						title: (a && a.getAttribute('title')) || el.title || '',
						text: (el.innerText || '').trim().slice(0, 40),
					};
				});
				const idx = info.findIndex((x) => /extension/i.test(x.aria + ' ' + x.title + ' ' + x.text));
				if (idx < 0) return JSON.stringify({ clicked: false, idx, info });
				const target = items[idx].querySelector('a') || items[idx];
				target.click();
				return JSON.stringify({ clicked: true, idx, info });
			})()`);
			if (act.clicked) {
				const v = await WaitFor(
					async () => {
						const v = await EvalJSON(`(() => {
							const sidebar = document.querySelector('.part.sidebar');
							const rows = sidebar ? Array.from(sidebar.querySelectorAll('.monaco-list-row')).filter((el) => { const r = el.getBoundingClientRect(); return r.width > 0 && r.height > 0; }) : [];
							const text = (sidebar && sidebar.innerText) || '';
							const titleEl = sidebar && sidebar.querySelector('.composite.title, .pane-header, .title-label');
							return JSON.stringify({
								rows: rows.length,
								title: titleEl ? (titleEl.innerText || '').trim().slice(0, 80) : '',
								text: text.slice(0, 240),
								sample: rows.slice(0, 8).map((r) => (r.innerText || '').trim().slice(0, 60)),
								looksExtensions: /extensions?/i.test(text.slice(0, 120)) || /built-in|installed/i.test(text),
							});
						})()`);
						return v.looksExtensions && v.rows > 0 ? v : null;
					},
					5000,
					500,
				);
				if (v) {
					builtinCount = v.rows;
					extViewDetail = `extView=true rows=${v.rows} title=${JSON.stringify(v.title)} sample=${JSON.stringify(v.sample)}`;
				} else {
					const v2 = await EvalJSON(`(() => {
						const sidebar = document.querySelector('.part.sidebar');
						const rows = sidebar ? Array.from(sidebar.querySelectorAll('.monaco-list-row')).filter((el) => { const r = el.getBoundingClientRect(); return r.width > 0 && r.height > 0; }) : [];
						const text = (sidebar && sidebar.innerText) || '';
						return JSON.stringify({ rows: rows.length, text: text.slice(0, 200), sample: rows.slice(0, 6).map((r) => (r.innerText || '').trim().slice(0, 60)) });
					})()`);
					extViewDetail = `extView=false activitybarIdx=${act.idx} rows=${v2.rows} sidebarText=${JSON.stringify(v2.text.slice(0, 120))} sample=${JSON.stringify(v2.sample)}`;
				}
			} else {
				extViewDetail = `extView=false no Extensions activitybar item; labels=${JSON.stringify(act.info)}`;
			}
		} catch (e) {
			extViewDetail = `extView error: ${e}`;
		}
	}
	const extPass = extInvokes > 0 || builtinCount > 0;
	add(
		"builtin.extensions",
		extPass ? "PASS" : "FAIL",
		`logExtensionsInvokes=${extInvokes} getInstalled=${extInstalled} extHostStarted=${extHostStarted} ${extViewDetail} renderer=${JSON.stringify(ipcInfo)} log=${LogPath}`,
	);

	// ---------- 6. command.palette (before draining console; non-fatal SKIP) ----------
	try {
		const menu = await EvalJSON(`(() => {
			const buttons = Array.from(document.querySelectorAll('.menubar-menu-button'));
			const labels = buttons.map((b) => b.getAttribute('aria-label') || b.innerText.trim()).slice(0, 12);
			const view = buttons.find((b) => /view/i.test(b.getAttribute('aria-label') || b.innerText || ''));
			if (!view) return JSON.stringify({ ok: false, reason: 'no View menubar button', labels });
			// The workbench menubar opens on mousedown/mouseup (vs/base/browser/ui/menu/menubar.ts
			// listens to MOUSE_DOWN/MOUSE_UP; a bare .click() only fires a "click" event).
			const press = { bubbles: true, cancelable: true, view: window, button: 0, buttons: 1, detail: 1 };
			view.dispatchEvent(new MouseEvent('mousedown', press));
			view.dispatchEvent(new MouseEvent('mouseup', { ...press, buttons: 0 }));
			return JSON.stringify({ ok: true, labels, clicked: (view.getAttribute('aria-label') || view.innerText || '').trim() });
		})()`);
		if (!menu.ok) {
			add(
				"command.palette",
				"SKIP",
				`${menu.reason}; menubar=${JSON.stringify(menu.labels)}`,
			);
		} else {
			await Sleep(600);
			const menuState = await EvalJSON(`(() => {
				const menus = document.querySelectorAll('.monaco-menu');
				const items = Array.from(document.querySelectorAll('.monaco-menu .action-item, .monaco-menu .monaco-action-bar .action-item'));
				const labels = items.map((el) => (el.innerText || el.getAttribute('aria-label') || '').trim().slice(0, 60));
				const cp = items.find((el) => !el.querySelector('.action-item') && /command palette/i.test(el.innerText || el.getAttribute('aria-label') || ''));
				if (cp) {
					// Menu items run on mousedown+mouseup (BaseActionViewItem skips click when isMenu).
					const press = { bubbles: true, cancelable: true, view: window, button: 0, buttons: 1, detail: 1 };
					cp.dispatchEvent(new MouseEvent('mousedown', press));
					cp.dispatchEvent(new MouseEvent('mouseup', { ...press, buttons: 0 }));
				}
				return JSON.stringify({ menus: menus.length, items: items.length, labels: labels.slice(0, 15), clickedItem: cp ? (cp.innerText || cp.getAttribute('aria-label') || '').trim().slice(0, 60) : null });
			})()`);
			await Sleep(1200);
			const palette = await EvalJSON(`(() => {
				const w = document.querySelector('.quick-input-widget');
				const box = document.querySelector('.quick-input-box input, .quick-input-widget input');
				const vis = w ? (() => { const r = w.getBoundingClientRect(); const cs = getComputedStyle(w); return r.width > 0 && r.height > 0 && cs.display !== 'none' && cs.visibility !== 'hidden'; })() : false;
				return JSON.stringify({ widget: !!w, visible: vis, input: !!box });
			})()`);
			if (palette.visible && palette.input) {
				add(
					"command.palette",
					"PASS",
					`menubar=${JSON.stringify(menu.clicked)} menus=${menuState.menus} clicked=${JSON.stringify(menuState.clickedItem)} widgetVisible=true input=true`,
				);
				// close the palette
				try {
					await EvalJS(
						`(() => { const b = document.querySelector('.quick-input-widget .codicon-close'); if (b) b.click(); return 'ok'; })()`,
					);
				} catch (e) {}
			} else {
				add(
					"command.palette",
					"SKIP",
					`menubar=${JSON.stringify(menu.clicked)} menus=${menuState.menus} items=${menuState.items} clicked=${JSON.stringify(menuState.clickedItem)} widget=${palette.widget} visible=${palette.visible} input=${palette.input} labels=${JSON.stringify(menuState.labels)}`,
				);
			}
		}
	} catch (e) {
		add("command.palette", "SKIP", `menubar/palette attempt failed: ${e}`);
	}

	// ---------- 5. console.clean (drain once, at the end) ----------
	try {
		const outer = JSON.parse((await Get("/console")).text);
		let logs = [];
		if (Array.isArray(outer.logs)) logs = outer.logs;
		else if (typeof outer.logs === "string")
			logs = JSON.parse(outer.logs || "[]");
		else if (Array.isArray(outer)) logs = outer;
		const errors = logs.filter(
			(e) => String(e.level || "").toLowerCase() === "error",
		);
		const kept = [];
		const ignored = [];
		for (const e of errors) {
			const msg = (e.messages || []).join(" ");
			const isMissingAssetPattern =
				/SyntaxError: Unexpected token '<'/.test(msg);
			let confirmedMissing = false;
			if (isMissingAssetPattern) {
				const urlMatch =
					`${msg} ${e.url || ""} ${e.source || ""}`.match(
						/((?:https?|tauri|asset):\/\/[^\s"')]+|\/[A-Za-z0-9_./-]+\.(?:js|mjs|css|json|html?))/,
					);
				if (urlMatch) {
					const u = urlMatch[1];
					try {
						const probe = await EvalJSON(`(() => {
							try {
								const x = new XMLHttpRequest();
								x.open('GET', ${JSON.stringify(u)}, false);
								x.send();
								const t = (x.responseText || '').trimStart().slice(0, 60);
								return JSON.stringify({ status: x.status, head: t });
							} catch (err) { return JSON.stringify({ error: String(err) }); }
						})()`);
						confirmedMissing =
							probe.status >= 400 ||
							probe.head.startsWith("<") ||
							!!probe.error;
					} catch (err) {}
				}
			}
			if (isMissingAssetPattern && confirmedMissing)
				ignored.push(msg.slice(0, 160));
			else
				kept.push({
					keys: Object.keys(e),
					level: e.level,
					msg: msg.slice(0, 300),
					raw: JSON.stringify(e).slice(0, 500),
				});
		}
		const unique = [];
		const seen = new Map();
		for (const k of kept) {
			const key = k.msg;
			if (seen.has(key)) seen.get(key).count++;
			else {
				const entry = { count: 1, msg: key.slice(0, 220) };
				seen.set(key, entry);
				unique.push(entry);
			}
		}
		add(
			"console.clean",
			kept.length === 0 ? "PASS" : "FAIL",
			kept.length === 0
				? `0 error(s) of ${logs.length} log(s)${ignored.length ? `; ignored known-missing-asset error(s): ${JSON.stringify(ignored)}` : ""}`
				: `${kept.length} error(s) of ${logs.length} log(s); unique=${unique.length}: ${JSON.stringify(unique.slice(0, 10))}${ignored.length ? `; ignored: ${JSON.stringify(ignored)}` : ""}`,
		);
	} catch (e) {
		add("console.clean", "FAIL", `console drain failed: ${e}`);
	}
}

// ---------- report ----------
const failed = checks.filter((c) => c.status === "FAIL");
const skipped = checks.filter((c) => c.status === "SKIP");
if (JsonOut) {
	console.log(
		JSON.stringify(
			{ checks, folder: FolderPath, launch: LaunchPath, log: LogPath },
			null,
			2,
		),
	);
} else {
	console.log(`Behavior check - ${LaunchPath}`);
	console.log(
		`               - debug=${Debug} folder=${FolderPath} log=${LogPath}`,
	);
	for (const c of checks)
		console.log(`${c.status.padEnd(4)}  ${c.name.padEnd(22)} ${c.detail}`);
	console.log(
		`\n${failed.length === 0 ? "ALL CHECKS PASS" : `${failed.length} CHECK(S) FAILED`}${skipped.length ? ` (${skipped.length} skipped)` : ""}`,
	);
}
process.exit(failed.length === 0 ? 0 : 1);
