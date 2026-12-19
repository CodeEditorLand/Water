import { A } from './extHost.helper';

function localHelper(): number {
	return 1;
}

const workspace: typeof vscode.workspace = {
	pick: (): Thenable<string | undefined> => {
		return A();
	},
	observed: (): number => {
		return localHelper();
	},
	pure: (): number => {
		return 1;
	},
};
