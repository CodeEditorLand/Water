export interface UIRow {

	readonly command: string;

	readonly container?: string;

	readonly id: string;

	readonly kind: "command" | "menu" | "view";

	readonly menu?: string;

	readonly title?: string;

	readonly view?: string;
}

export const UI_SCENARIOS = __TABLE__;

export const UI_COUNTS = __COUNTS__;

export type UIScenario = (typeof UI_SCENARIOS)[number];

export const UI_BY_ID: Readonly<Record<string, UIRow>> = Object.fromEntries(
	UI_SCENARIOS.map((Row) => [Row.id, Row]),
) as unknown as Readonly<Record<string, UIRow>>;

export function FindScenario(ID: string): UIRow | undefined {

	return UI_BY_ID[ID];
}
