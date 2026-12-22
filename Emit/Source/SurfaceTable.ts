export interface SurfaceRow {

	readonly declared: boolean;

	readonly id: string;

	readonly kind: "callable" | "field";

	readonly name: string;

	readonly namespace: string;

	readonly observed: boolean;

	readonly surface: string;
}

export const SURFACE_TABLE = __TABLE__;

export type SurfaceEntry = (typeof SURFACE_TABLE)[number];

export type SurfaceID = SurfaceEntry["id"];

export const SURFACE_IDS: readonly SurfaceID[] = SURFACE_TABLE.map(
	(Row) => Row.id,
);

export const SURFACE_BY_ID: Readonly<Record<SurfaceID, SurfaceRow>> =
	Object.fromEntries(
		SURFACE_TABLE.map((Row) => [Row.id, Row] as const),
	) as Readonly<Record<SurfaceID, SurfaceRow>>;

export function FindSurface(ID: SurfaceID): SurfaceRow | undefined {

	return SURFACE_BY_ID[ID];
}
