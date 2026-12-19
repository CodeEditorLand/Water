import { CommandsRegistry } from "../../../../platform/commands/common/commands.js";
import { IQuickInputService } from "../../../../platform/quickinput/common/quickInput.js";

export const PICK_FIXTURE_COMMAND_ID = "_workbench.pickFixtureFolder";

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
