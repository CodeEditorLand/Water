import {
	A,
	PickChainedFolder,
	PickFolder,
	PickMissing,
} from "./extHost.helper";

function localHelper(): number {
	return 1;
}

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
