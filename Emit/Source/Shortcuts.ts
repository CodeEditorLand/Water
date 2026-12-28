export interface ShortcutRow {

	readonly args: string;

	readonly kind: "default" | "grammar" | "handler" | "pure";

	readonly provider: string;

	readonly result: string;

	readonly surface: string;
}

export const SHORTCUT_TABLE = __TABLE__;

export type ShortcutEntry = (typeof SHORTCUT_TABLE)[number];

export type ShortcutSurface = ShortcutEntry["surface"];

export const SHORTCUT_SURFACES: readonly ShortcutSurface[] = Array.from(
	new Set(SHORTCUT_TABLE.map((Row) => Row.surface)),
);

export function FindShortcuts(
	Surface: ShortcutSurface,
): readonly ShortcutRow[] {

	return SHORTCUT_TABLE.filter((Row) => Row.surface === Surface);
}
