#!/usr/bin/env node
// Script/ReleaseCheck.mjs - product-build release hygiene (F9).
//
// Proves a product build carries no dev logging / telemetry / debug surface:
//   1. Element/Mountain/Cargo.toml `[features] default = [...]` must not
//      contain DevLog, Telemetry, Debug, DebugREPL or ResearchPreview.
//   2. A built binary (or bundle directory) is scanned for the forbidden
//      strings `[DEV:`, `dev_log`, `otel_`, `opentelemetry`, `OpenTelemetry`.
//
// Usage: node ReleaseCheck.mjs [--bundle <path>] [--cargo <path>] [--strict]
//   --bundle  binary or bundle directory to scan
//             (default Target/debug/bundle/macos/Mountain.app/Contents/MacOS/Mountain)
//   --cargo   Cargo.toml to inspect (default Element/Mountain/Cargo.toml)
//   --strict  exit non-zero when forbidden strings are found in the binary;
//             without it, binary findings are reported but do not fail the run
//             (a debug build is expected to carry them).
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

const ScriptDir = dirname(fileURLToPath(import.meta.url));
const RepoRoot = resolve(ScriptDir, "../../../..");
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

// ---------- 2. Binary / bundle string scan ----------
const CountBytes = (buf, needle) => {
	const hay = buf;
	const pin = Buffer.from(needle, "utf8");
	let count = 0;
	let idx = 0;
	while ((idx = hay.indexOf(pin, idx)) !== -1) {
		count++;
		idx += pin.length;
	}
	return count;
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
	for (const s of ForbiddenStrings)
		add(`bundle.${s}`, false, "not scanned (missing bundle)");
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
				ForbiddenStrings.map((s) => [s, 0]),
			);
			for (const file of files) {
				const buf = readFileSync(file);
				for (const s of ForbiddenStrings)
					totals[s] += CountBytes(buf, s);
			}
			for (const s of ForbiddenStrings) {
				const n = totals[s];
				add(
					`bundle.${s}`,
					n === 0,
					`count=${n}${n > 0 && !Strict ? " (non-strict: allowed)" : ""}`,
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
	(c) => !c.pass && c.name.startsWith("bundle.") && c.name !== "bundle.path",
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
