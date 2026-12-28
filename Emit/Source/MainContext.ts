// Water owns only the facts the generated MainThreadProtocol.ts does not:
// shape metadata, observed method keys and the canonical digest. The
// MainThreadProtocol.ts MainThreadMethodRows table is the sole method,
// ownership and wire inventory; Cocoon's Protocol/MainContext inventory
// derives method rows, per-shape methods and counts from it at module load.

export interface MainContextShapeMetadataRow {
	readonly Corroborated: boolean;

	readonly Product: boolean;

	readonly Shape: string;

	readonly State: string;

	readonly Surface: string;
}

export const MAIN_CONTEXT_SHAPE_ROWS =
	[] as unknown as readonly MainContextShapeMetadataRow[];

export const MAIN_CONTEXT_OBSERVED =
	[] as unknown as readonly string[];

export const DIGEST = "";
