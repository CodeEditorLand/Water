/**
 * # Water/Extension/Synthetic/Wrapper/Wrapper.ts: synthetic activation wrapper
 *
 * @module Water/Extension/Synthetic/Wrapper
 *
 * ## Contract
 *
 * - Preserves the Rest-compiled `exports.activate` as `__WaterSyntheticBaseActivate` and replaces `exports.activate`.
 * - The replacement calls the base activation, pushes `__WaterSyntheticCommands()` into `Context.subscriptions`, and schedules `__WaterSyntheticRun()` after 3000 ms with failures swallowed.
 *
 * ## Limits
 *
 * - Compiled by Rest at build time into `Extension::Synthetic::Wrapper::Text` and appended to extension.js; not a runnable module on its own.
 * - Does not await the synthetic run or report its result to the caller.
 */

const __WaterSyntheticBaseActivate = exports.activate;

/** Activate the base extension, register synthetic commands and run the synthetic calls. */
exports.activate = function (Context: any): void {
	if (typeof __WaterSyntheticBaseActivate === "function") {
		__WaterSyntheticBaseActivate(Context);
	}

	if (Context && Context.subscriptions) {
		Context.subscriptions.push(...__WaterSyntheticCommands());
	}

	setTimeout(() => {
		__WaterSyntheticRun().catch(() => undefined);
	}, 3000);
};
