// Minimal vscode module stub used by the typed-argument synthesis test
// harness. Copied to <out>/node_modules/vscode/index.js at test time so the
// generated extension.js resolves `require("vscode")` against it.

class Position {

	constructor(line, character) {
		this.line = line;

		this.character = character;
	}
}

class Range {

	constructor(startLine, startCharacter, endLine, endCharacter) {
		this.start = { character: startCharacter, line: startLine };

		this.end = { character: endCharacter, line: endLine };
	}
}

class Location {

	constructor(uri, position) {
		this.uri = uri;

		this.position = position;
	}
}

class CancellationTokenSource {

	constructor() {
		this.token = {
			isCancellationRequested: false,

			onCancellationRequested() {
				return { dispose() {} };
			},
		};
	}
}

class Disposable {

	constructor(fn) {
		this.dispose = fn;
	}
}

const Uri = {

	file(path) {
		return { fsPath: path, path: path, scheme: "file" };
	},

	parse(value) {
		return { path: value, scheme: "untitled" };
	},
};

const workspace = {

	openTextDocument(uri) {
		return Promise.resolve({ kind: "TextDocument", uri: uri });
	},
};

module.exports = {

	CancellationTokenSource,

	Disposable,

	Location,

	Position,

	Range,

	Uri,

	commands: {},

	languages: {},

	window: {},

	workspace,
};
