export function A(): Thenable<string | undefined> {
	return B();
}

export function B(): Thenable<string | undefined> {
	const proxy = rpc.getProxy(MainContext.MainThreadQuickOpen);

	return proxy.$showQuickPick({});
}

export function PickFolder(): Thenable<string | undefined> {
	return commands.executeCommand("_workbench.pickFixtureFolder");
}

export function PickChainedFolder(): Thenable<string | undefined> {
	return commands.executeCommand("_workbench.pickFixtureChainedFolder");
}

export function PickMissing(): Thenable<string | undefined> {
	return commands.executeCommand("_workbench.notRegistered");
}
