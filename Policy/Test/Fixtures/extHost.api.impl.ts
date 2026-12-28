/**
 * # Water/Policy/Test/Fixtures/extHost.api.impl.ts: fixture workspace API implementation for policy analysis
 *
 * @module Water/Policy/Test/Fixtures/extHost.api.impl
 *
 * ## Contract
 *
 * - `workspace`: fixture `vscode.workspace` object whose `observed`, `pick`, `pickChainedFolder`, `pickFolder`, `pickMissing` and `pure` methods exercise direct, RPC-proxied, command-chained, folder-pick and missing-command call shapes.
 *
 * ## Limits
 *
 * - Test fixture only: it does not implement the full `vscode.workspace` surface.
 */
import {
	A,
	PickChainedFolder,
	PickFolder,
	PickMissing,
} from "./extHost.helper";

/** Local helper called directly to exercise a same-module call edge. */
function localHelper(): number {

	return 1;
}

/** Fixture workspace API; methods delegate to local or imported helpers. */
const workspace: typeof vscode.workspace = {

	observed: (): number => {
		return localHelper();
	},

	pick: (): Thenable<string | undefined> => {
		return A();
	},

	pickChainedFolder: (): Thenable<string | undefined> => {
		return PickChainedFolder();
	},

	pickFolder: (): Thenable<string | undefined> => {
		return PickFolder();
	},

	pickMissing: (): Thenable<string | undefined> => {
		return PickMissing();
	},

	pure: (): number => {
		return 1;
	},
};
