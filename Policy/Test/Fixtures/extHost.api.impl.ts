import { A, PickChainedFolder, PickFolder, PickMissing } from './extHost.helper';

function localHelper(): number {
	return 1;
}

const workspace: typeof vscode.workspace = {
	pick: (): Thenable<string | undefined> => {
		return A();
	},
	pickFolder: (): Thenable<string | undefined> => {
		return PickFolder();
	},
	pickChainedFolder: (): Thenable<string | undefined> => {
		return PickChainedFolder();
	},
	pickMissing: (): Thenable<string | undefined> => {
		return PickMissing();
	},
	observed: (): number => {
		return localHelper();
	},
	pure: (): number => {
		return 1;
	},
};
