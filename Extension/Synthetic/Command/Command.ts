/**
 * # Water/Extension/Synthetic/Command/Command.ts: synthetic command push template
 *
 * @module Water/Extension/Synthetic/Command
 *
 * ## Contract
 *
 * - Template body pushes one `waterProbe.call.<Method>` command per schema method; Rest's `Compile::Probe!` substitutes `WATERMETHOD` before compiling it into `Extension::Synthetic::Command_Text`.
 * - `MUST` route the command through `__WaterSyntheticCall("VSCodeAPI/languages/<Method>", __WaterSyntheticCalls.<Method>)`.
 *
 * ## Limits
 *
 * - Not a runnable module on its own; the placeholder must be substituted first.
 */

Commands.push(
	VSCode.commands.registerCommand("waterProbe.call.WATERMETHOD", () =>
		__WaterSyntheticCall(
			"VSCodeAPI/languages/WATERMETHOD",

			__WaterSyntheticCalls.WATERMETHOD,
		),
	),
);
