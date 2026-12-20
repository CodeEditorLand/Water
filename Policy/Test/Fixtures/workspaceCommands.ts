/**
 * # Water/Policy/Test/Fixtures/workspaceCommands.ts: fixture command registrations for workspace pick tests
 *
 * @module Water/Policy/Test/Fixtures/workspaceCommands
 *
 * ## Contract
 *
 * - `PICK_FIXTURE_COMMAND_ID`: `_workbench.pickFixtureFolder`.
 * - `PICK_CHAINED_FIXTURE_COMMAND_ID`: `_workbench.pickFixtureChainedFolder`.
 * - `MUST` register both commands on `CommandsRegistry`; each resolves `IQuickInputService` and calls `pick([], {})`.
 *
 * ## Limits
 *
 * - Test fixture only: the chained command resolves `IQuickInputService` inline instead of reusing the first handler.
 */
import { CommandsRegistry } from "../../../../platform/commands/common/commands.js";

import { IQuickInputService } from "../../../../platform/quickinput/common/quickInput.js";

/** Command id for the fixture folder pick. */
export const PICK_FIXTURE_COMMAND_ID = "_workbench.pickFixtureFolder";

/** Command id for the chained fixture folder pick. */
export const PICK_CHAINED_FIXTURE_COMMAND_ID =
	"_workbench.pickFixtureChainedFolder";

CommandsRegistry.registerCommand(
	PICK_FIXTURE_COMMAND_ID,

	async function (accessor) {
		const quickInputService = accessor.get(IQuickInputService);

		return quickInputService.pick([], {});
	},
);

CommandsRegistry.registerCommand(
	PICK_CHAINED_FIXTURE_COMMAND_ID,

	async function (accessor) {
		return accessor.get(IQuickInputService).pick([], {});
	},
);
