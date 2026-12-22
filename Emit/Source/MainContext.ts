export interface MainContextShapeRow {

	readonly Corroborated: boolean;

	readonly Methods: readonly string[];

	readonly Product: boolean;

	readonly Relay: number;

	readonly Shape: string;

	readonly State: string;

	readonly Surface: string;

	readonly Upstream: number;
}

export interface MainContextMethodRow {

	readonly Evidence: string;

	readonly Kind: "Relay" | "Upstream";

	readonly Method: string;

	readonly Shape: string;

	readonly Surface: string;
}

export const MAIN_CONTEXT_ROWS = __SHAPES__;

export const MAIN_CONTEXT_METHODS = __METHODS__;

export const MAIN_CONTEXT_COUNT = __SHAPE_COUNT__;

export const METHOD_COUNT = __METHOD_COUNT__;

export const RELAY_COUNT = __RELAY_COUNT__;

export const UPSTREAM_COUNT = __UPSTREAM_COUNT__;

export const DIGEST = __DIGEST__;

export type MainContextShape = (typeof MAIN_CONTEXT_ROWS)[number];

export type MainContextMethod = (typeof MAIN_CONTEXT_METHODS)[number];

export const MAIN_CONTEXT_BY_SURFACE: Readonly<
	Record<string, MainContextShapeRow>
> = __SHAPE_MAP__;

export function Find_Shape(Surface: string): MainContextShapeRow | undefined {

	return MAIN_CONTEXT_BY_SURFACE[Surface];
}

export const MAIN_CONTEXT_METHOD_BY_KEY: Readonly<
	Record<string, MainContextMethodRow>
> = __METHOD_MAP__;

export function Find_Method(
	Surface: string,

	Method: string,
): MainContextMethodRow | undefined {

	return MAIN_CONTEXT_METHOD_BY_KEY[`${Surface}/${Method}`];
}
