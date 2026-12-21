#!/usr/bin/env node
// Script/ReleaseCheck.mjs - product-build release hygiene (F9).
//
// Proves a product build carries no dev logging / telemetry / debug surface:
//   1. Element/Mountain/Cargo.toml `[features] default = [...]` must not
//      contain DevLog, Telemetry, Debug, DebugREPL or ResearchPreview.
//   2. Element/Mountain/Cargo.toml must not declare a non-optional
//      `opentelemetry` dependency, and Cargo.lock must have no
//      `opentelemetry` package reachable from the `Mountain` package.
//   3. A built binary (or bundle directory) is scanned for the forbidden
//      strings `[DEV:`, `dev_log`, `otel_`, `opentelemetry`, `OpenTelemetry`.
//      Matches are bucketed: occurrences inside embedded frontend asset path
//      keys (`/Static/.../*.js` or `*.ts`) are reported as
//      `frontend_asset_paths` and ignored; everything else is reported as
//      `rust_symbols` and is the only bucket `--strict` gates on.
//
// Usage: node ReleaseCheck.mjs [--bundle <path>] [--cargo <path>] [--strict]
//   --bundle  binary or bundle directory to scan
//             (default Target/debug/bundle/macos/Mountain.app/Contents/MacOS/Mountain)
//   --cargo   Cargo.toml to inspect (default Element/Mountain/Cargo.toml)
//   --strict  exit non-zero when forbidden `rust_symbols` are found in the
//             binary; without it, binary findings are reported but do not fail
//             the run (a debug build is expected to carry them).
//             `frontend_asset_paths` are informational and never fail.
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { dirname, isAbsolute, join, resolve } from "node:path";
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

const RepoRoot = resolve(
	dirname(fileURLToPath(import.meta.url)),
	"../../../..",
);
const BundleArg = Arg("bundle", "");
const CargoArg = Arg("cargo", "");
const Strict = Has("strict");

const BundlePath = BundleArg
	? isAbsolute(BundleArg)
		? BundleArg
		: resolve(RepoRoot, BundleArg)
	: resolve(
			RepoRoot,
			"Target/debug/bundle/macos/Mountain.app/Contents/MacOS/Mountain",
		);
const CargoPath = CargoArg
	? isAbsolute(CargoArg)
		? CargoArg
		: resolve(RepoRoot, CargoArg)
	: resolve(RepoRoot, "Element/Mountain/Cargo.toml");

const ForbiddenFeatures = [
	"DevLog",
	"Telemetry",
	"Debug",
	"DebugREPL",
	"ResearchPreview",
];
const ForbiddenStrings = [
	"[DEV:",
	"dev_log",
	"otel_",
	"opentelemetry",
	"OpenTelemetry",
];

const checks = [];
const add = (name, pass, detail) => {
	checks.push({ detail, name, pass });
};

// ---------- 1. Cargo.toml default features ----------
// Extract the `[features]` table and the `default = [ ... ]` array from it,
// stripping `#` comments that sit outside quoted strings.
const StripComments = (text) =>
	text
		.split("\n")
		.map((line) => {
			let inString = false;
			for (let i = 0; i < line.length; i++) {
				const ch = line[i];
				if (ch === '"') inString = !inString;
				else if (ch === "#" && !inString) return line.slice(0, i);
			}
			return line;
		})
		.join("\n");

const ParseDefaultFeatures = (toml) => {
	const clean = StripComments(toml);
	const header = clean.match(/^[ 	]*\[features\][ 	]*$/m);
	if (!header) return { features: [], found: false };
	const rest = clean.slice(header.index + header[0].length);
	const nextHeader = rest.search(/^[ 	]*\[[^\]]+\][ 	]*$/m);
	const body = nextHeader < 0 ? rest : rest.slice(0, nextHeader);
	const defaultMatch = body.match(/(?:^|\n)[ \t]*default[ \t]*=[ \t]*\[/);
	if (!defaultMatch) return { features: [], found: false };
	const start = defaultMatch.index + defaultMatch[0].length;
	let depth = 1;
	let end = -1;
	for (let i = start; i < body.length; i++) {
		const ch = body[i];
		if (ch === "[") depth++;
		else if (ch === "]") {
			depth--;
			if (depth === 0) {
				end = i;
				break;
			}
		}
	}
	if (end < 0) return { features: [], found: false };
	const inner = body.slice(start, end);
	const features = [];
	const re = /"([^"]*)"/g;
	let m;
	while ((m = re.exec(inner))) features.push(m[1]);
	return { features, found: true };
};

if (!existsSync(CargoPath)) {
	add("cargo.default", false, `missing ${CargoPath}`);
} else {
	try {
		const { found, features } = ParseDefaultFeatures(
			readFileSync(CargoPath, "utf8"),
		);
		if (!found) {
			add(
				"cargo.default",
				false,
				`no [features] default array in ${CargoPath}`,
			);
		} else {
			const present = ForbiddenFeatures.filter((f) =>
				features.includes(f),
			);
			add(
				"cargo.default",
				present.length === 0,
				present.length === 0
					? `default=${features.length} feature(s), none forbidden`
					: `forbidden in default: ${present.join(", ")}`,
			);
			for (const f of ForbiddenFeatures) {
				const hit = features.includes(f);
				add(
					`cargo.feature.${f}`,
					!hit,
					hit ? "present in default" : "absent from default",
				);
			}
		}
	} catch (e) {
		add("cargo.default", false, String(e));
	}
}

// ---------- 1b. Cargo opentelemetry dependency ----------
// Inspect the dependency tables for any `opentelemetry*` crate that is not
// optional, and walk Cargo.lock from the `Mountain` package to prove no
// opentelemetry crate is reachable.
const ParseDependencies = (toml) => {
	const clean = StripComments(toml);
	const deps = [];
	let section = "";
	for (const line of clean.split("\n")) {
		const header = line.match(/^[ \t]*\[([^\]]+)\][ \t]*$/);
		if (header) {
			section = header[1].trim();
			continue;
		}
		if (
			section !== "dependencies" &&
			section !== "build-dependencies" &&
			section !== "dev-dependencies"
		)
			continue;
		const m = line.match(
			/^[ \t]*("?[A-Za-z0-9_-]+"?)[ \t]*=[ \t]*(.*)$/,
		);
		if (!m) continue;
		deps.push({
			name: m[1].replace(/"/g, ""),
			optional:
				/(?:^|[{,[ ])[ \t]*optional[ \t]*=[ \t]*true\b/.test(m[2]),
			section,
		});
	}
	return deps;
};

const ParseLockPackages = (text) => {
	const packages = new Map();
	const blocks = text.split(/\n\[\[package\]\]\n/).slice(1);
	for (const block of blocks) {
		const nameMatch = block.match(/^name = "([^"]+)"/m);
		if (!nameMatch) continue;
		const name = nameMatch[1];
		const depsMatch = block.match(/^dependencies = \[([\s\S]*?)\]/m);
		const deps = depsMatch
			? [...depsMatch[1].matchAll(/"([^"]+)"/g)].map((m) =>
					m[1].split(" ")[0],
				)
			: [];
		if (!packages.has(name)) packages.set(name, new Set());
		for (const d of deps) packages.get(name).add(d);
	}
	return packages;
};

const ReachablePackages = (packages, root) => {
	const seen = new Set();
	const stack = [root];
	while (stack.length > 0) {
		const name = stack.pop();
		if (seen.has(name)) continue;
		seen.add(name);
		for (const dep of packages.get(name) ?? []) {
			if (!seen.has(dep)) stack.push(dep);
		}
	}
	return seen;
};

if (existsSync(CargoPath)) {
	try {
		const toml = readFileSync(CargoPath, "utf8");
		const otelDeps = ParseDependencies(toml).filter((d) =>
			d.name.toLowerCase().includes("opentelemetry"),
		);
		const nonOptional = otelDeps.filter((d) => !d.optional);
		const lockCandidates = [
			resolve(RepoRoot, "Cargo.lock"),
			resolve(dirname(CargoPath), "Cargo.lock"),
		];
		const lockPath = lockCandidates.find((p) => existsSync(p));
		let lockReachable = null;
		if (lockPath) {
			const reachable = ReachablePackages(
				ParseLockPackages(readFileSync(lockPath, "utf8")),
				"Mountain",
			);
			lockReachable = [...reachable].filter((n) =>
				n.toLowerCase().includes("opentelemetry"),
			);
		}
		const problems = [];
		if (nonOptional.length > 0)
			problems.push(
				`non-optional Cargo.toml dep(s): ${nonOptional
					.map((d) => `${d.name} (${d.section})`)
					.join(", ")}`,
			);
		if (!lockPath) problems.push(`missing ${lockCandidates[0]}`);
		else if (lockReachable.length > 0)
			problems.push(
				`Cargo.lock opentelemetry reachable from Mountain: ${lockReachable.join(", ")}`,
			);
		add(
			"cargo.opentelemetry",
			problems.length === 0,
			problems.length === 0
				? `no opentelemetry dependency${
						otelDeps.length > 0
							? ` (optional: ${otelDeps.map((d) => d.name).join(", ")})`
							: ""
					}; no opentelemetry package reachable from Mountain in Cargo.lock`
				: problems.join("; "),
		);
	} catch (e) {
		add("cargo.opentelemetry", false, String(e));
	}
}

// ---------- 2. Binary / bundle string scan ----------
// An occurrence is an embedded frontend asset path key when the printable
// token containing it is a `/Static/...` path ending in `.js` or `.ts`
// (Tauri's embedded asset map keys, e.g.
// `/Static/Application/vs/workbench/common/sessionArtifactOpenTelemetry.js`).
// Everything else counts as a Rust symbol / log literal.
const IsFrontendAssetPath = (buf, index, length) => {
	// Bound the context walk: asset path keys are short, and unbounded
	// printable runs in a 245 MB binary would allocate megabytes per match.
	const Window = 512;
	let start = index;
	const minStart = Math.max(0, index - Window);
	while (start > minStart) {
		const c = buf[start - 1];
		if (c < 0x20 || c > 0x7e) break;
		start--;
	}
	let end = index + length;
	const maxEnd = Math.min(buf.length, index + length + Window);
	while (end < maxEnd) {
		const c = buf[end];
		if (c < 0x20 || c > 0x7e) break;
		end++;
	}
	const token = buf.slice(start, end).toString("latin1");
	const re = /\/Static\/\S*\.(?:js|ts)(?:[?#]\S*)?/g;
	let m;
	while ((m = re.exec(token))) {
		const a = start + m.index;
		const b = a + m[0].length;
		if (index >= a && index + length <= b) return true;
	}
	return false;
};

const CollectFiles = (path) => {
	const st = statSync(path);
	if (st.isFile()) return [path];
	if (!st.isDirectory()) return [];
	const out = [];
	const walk = (dir) => {
		for (const entry of readdirSync(dir, { withFileTypes: true })) {
			const full = join(dir, entry.name);
			if (entry.isDirectory()) walk(full);
			else if (entry.isFile()) out.push(full);
		}
	};
	walk(path);
	return out;
};

if (!existsSync(BundlePath)) {
	add("bundle.path", false, `missing ${BundlePath}`);
	add("bundle.rust_symbols", false, "not scanned (missing bundle)");
	add("bundle.frontend_asset_paths", false, "not scanned (missing bundle)");
	for (const s of ForbiddenStrings) {
		add(`bundle.rust.${s}`, false, "not scanned (missing bundle)");
		add(`bundle.asset.${s}`, false, "not scanned (missing bundle)");
	}
} else {
	try {
		const files = CollectFiles(BundlePath);
		if (files.length === 0) {
			add("bundle.path", false, `no regular files under ${BundlePath}`);
		} else {
			add(
				"bundle.path",
				true,
				files.length === 1
					? BundlePath
					: `${files.length} file(s) under ${BundlePath}`,
			);
			const totals = Object.fromEntries(
				ForbiddenStrings.map((s) => [
					s,
					{ frontend_asset_paths: 0, rust_symbols: 0 },
				]),
			);
			for (const file of files) {
				const buf = readFileSync(file);
				for (const s of ForbiddenStrings) {
					const pin = Buffer.from(s, "utf8");
					let idx = 0;
					while ((idx = buf.indexOf(pin, idx)) !== -1) {
						if (IsFrontendAssetPath(buf, idx, pin.length))
							totals[s].frontend_asset_paths++;
						else totals[s].rust_symbols++;
						idx += pin.length;
					}
				}
			}
			const rustTotal = ForbiddenStrings.reduce(
				(sum, s) => sum + totals[s].rust_symbols,
				0,
			);
			const assetTotal = ForbiddenStrings.reduce(
				(sum, s) => sum + totals[s].frontend_asset_paths,
				0,
			);
			add(
				"bundle.rust_symbols",
				rustTotal === 0,
				`total=${rustTotal}${
					rustTotal > 0 && !Strict ? " (non-strict: allowed)" : ""
				}`,
			);
			for (const s of ForbiddenStrings) {
				const n = totals[s].rust_symbols;
				add(
					`bundle.rust.${s}`,
					n === 0,
					`count=${n}${
						n > 0 && !Strict ? " (non-strict: allowed)" : ""
					}`,
				);
			}
			add(
				"bundle.frontend_asset_paths",
				true,
				`total=${assetTotal} (embedded frontend asset path keys; ignored)`,
			);
			for (const s of ForbiddenStrings) {
				const n = totals[s].frontend_asset_paths;
				add(
					`bundle.asset.${s}`,
					true,
					`count=${n}${
						n > 0 ? " (frontend asset path key; ignored)" : ""
					}`,
				);
			}
		}
	} catch (e) {
		add("bundle.path", false, String(e));
	}
}

// ---------- report ----------
const failed = checks.filter((c) => !c.pass);
const defaultFailed = checks.some(
	(c) => !c.pass && c.name.startsWith("cargo."),
);
const bundlePathFailed = checks.some(
	(c) =>
		!c.pass &&
		(c.name === "bundle.path" || c.detail.startsWith("not scanned")),
);
const bundleStringFailed = checks.some(
	(c) =>
		!c.pass &&
		(c.name.startsWith("bundle.rust") ||
			c.name.startsWith("bundle.asset")),
);

console.log(`Release check - ${CargoPath}`);
console.log(`             - ${BundlePath}${Strict ? " (strict)" : ""}`);
for (const c of checks)
	console.log(
		`${c.pass ? "PASS" : "FAIL"}  ${c.name.padEnd(28)} ${c.detail}`,
	);

const exitFailure =
	defaultFailed || bundlePathFailed || (Strict && bundleStringFailed);
if (failed.length === 0) {
	console.log("\nALL CHECKS PASS");
} else if (exitFailure) {
	console.log(`\n${failed.length} CHECK(S) FAILED`);
} else {
	console.log(
		`\n${failed.length} CHECK(S) FAILED (non-strict: binary findings reported only; pass --strict to gate)`,
	);
}
process.exit(exitFailure ? 1 : 0);
