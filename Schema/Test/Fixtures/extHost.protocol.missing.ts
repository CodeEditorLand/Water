/**
 * # Water/Schema/Test/Fixtures/extHost.protocol.missing.ts: missing shape fixture
 *
 * @module Water/Schema/Test/Fixtures/extHost.protocol.missing
 *
 * ## Contract
 *
 * - `MainContext` references `MainThreadMissingShape`, which is never declared.
 *
 * ## Limits
 *
 * - Test fixture only: must be refused by `Schema::Schema::Protocol::Parse`.
 */

export const MainContext = {
	MainThreadMissing: createProxyIdentifier<MainThreadMissingShape>(
		"MainThreadMissing",
	),
};
