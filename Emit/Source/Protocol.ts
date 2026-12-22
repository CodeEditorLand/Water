export interface ProtocolShapeRow {

	readonly methodCount: number;

	readonly methods: readonly string[];

	readonly name: string;
}

export interface ProtocolMethodRow {

	readonly method: string;

	readonly shape: string;
}

export const PROTOCOL_SHAPES = __SHAPES__;

export const PROTOCOL_METHODS = __METHODS__;

export const PROTOCOL_COUNTS = __COUNTS__;

export type ProtocolShape = (typeof PROTOCOL_SHAPES)[number];

export type ProtocolShapeName = ProtocolShape["name"];

export const PROTOCOL_SHAPE_BY_NAME: Readonly<
	Record<ProtocolShapeName, ProtocolShapeRow>
> = __MAP__;

export function FindShape(
	Name: ProtocolShapeName,
): ProtocolShapeRow | undefined {

	return PROTOCOL_SHAPE_BY_NAME[Name];
}
