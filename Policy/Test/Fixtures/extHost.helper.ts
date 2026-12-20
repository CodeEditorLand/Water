/**
 * # Water/Policy/Test/Fixtures/extHost.helper.ts: fixture RPC and command call chains
 *
 * @module Water/Policy/Test/Fixtures/extHost.helper
 *
 * ## Contract
 *
 * - `A() -> Thenable<string | undefined>`: delegates to `B`.
 * - `B() -> Thenable<string | undefined>`: calls `rpc.getProxy(MainContext.MainThreadQuickOpen).$showQuickPick({})`.
 * - `PickFolder()`, `PickChainedFolder()`, `PickMissing()`: execute the corresponding fixture command ids via `commands.executeCommand`.
 *
 * ## Limits
 *
 * - Test fixture only: relies on ambient `rpc`, `MainContext` and `commands` globals.
 */

/** Delegate to the RPC quick-pick helper. */
export function A(): Thenable<string | undefined> {

	return B();
}

/** Call `$showQuickPick` through the quick-open proxy. */
export function B(): Thenable<string | undefined> {

	const proxy = rpc.getProxy(MainContext.MainThreadQuickOpen);

	return proxy.$showQuickPick({});
}

/** Execute the registered fixture folder-pick command. */
export function PickFolder(): Thenable<string | undefined> {

	return commands.executeCommand("_workbench.pickFixtureFolder");
}

/** Execute the registered chained fixture folder-pick command. */
export function PickChainedFolder(): Thenable<string | undefined> {

	return commands.executeCommand("_workbench.pickFixtureChainedFolder");
}

/** Execute an unregistered fixture command id. */
export function PickMissing(): Thenable<string | undefined> {

	return commands.executeCommand("_workbench.notRegistered");
}
