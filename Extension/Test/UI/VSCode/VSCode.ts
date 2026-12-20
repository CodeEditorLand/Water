/**
 * # Water/Extension/Test/UI/VSCode: minimal vscode stub for the UI driver test
 *
 * @module Water/Extension/Test/UI/VSCode
 *
 * ## Contract
 *
 * - Exports a minimal `vscode` module: `commands.executeCommand` pushes each
 *   command onto `globalThis.__WaterUICommands` and resolves,
 *   `commands.registerCommand` returns a disposable, `Uri.parse` returns an
 *   untitled URI, `workspace.openTextDocument` resolves a document and
 *   `window.showTextDocument` resolves.
 * - `Position` records its line and character for provider commands.
 *
 * ## Limits
 *
 * - Test harness only; it records no editor state and never runs a real
 *   workbench.
 */

class Position {

	line: number;

	character: number;

	constructor(Line: number, Character: number) {
		this.line = Line;

		this.character = Character;
	}
}

const Commands: string[] = ((globalThis as any).__WaterUICommands =
	(globalThis as any).__WaterUICommands || []);

const Uri: any = {

	parse(Value: string): any {
		return { path: Value, scheme: "untitled" };
	},

	file(Value: string): any {
		return { fsPath: Value, path: Value, scheme: "file" };
	},
};

const workspace: any = {

	openTextDocument(Item: any): Promise<any> {
		return Promise.resolve({ kind: "TextDocument", uri: Item });
	},
};

const Window: any = {

	activeTextEditor: undefined,

	showTextDocument(_Document: any): Promise<any> {
		return Promise.resolve();
	},
};

const commands: any = {

	executeCommand(Command: string, ..._Args: any[]): Promise<any> {
		Commands.push(Command);

		return Promise.resolve();
	},

	registerCommand(_Name: string, _Handler: any): any {
		return { dispose() {} };
	},
};

module.exports = {

	Position,

	Uri,

	commands,

	window: Window,

	workspace,
};
