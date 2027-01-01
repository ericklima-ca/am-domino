/**
 * Places the tiles on a table of any shape.
 *
 * Distances are in units of half a tile. The four arms leave the opening double
 * along the axes and each snakes inside its own quarter, turning the same way
 * round like a pinwheel, so arms can never collide. A tile's place depends only
 * on the tiles before it on the same arm, so nothing moves when a tile is
 * added, until the whole layout has to shrink to make room.
 */

/** The half towards the centre, then the exposed half. */
export type Halves = [inner: number, outer: number];

/** Centre in pixels from the middle of the table, and rotation in degrees. */
export interface Placed {
	x: number;
	y: number;
	angle: number;
}

export interface Layout {
	/** Pixels in half a tile. */
	unit: number;
	opening: Placed;
	/** One list per arm: left, right, up, down. */
	arms: Placed[][];
	/** Where the `next` tile of each arm would go. */
	next: (Placed | null)[];
}

type Vector = [x: number, y: number];

/** A half-tile square on an arm's path, in the arm's own coordinates. */
interface Cell {
	along: number;
	across: number;
	/** Whether the path goes straight through, leaving room for a double. */
	straight: boolean;
}

/** Direction each arm leaves in, and the side it turns to. */
const FRAMES: { along: Vector; across: Vector }[] = [
	{ along: [-1, 0], across: [0, -1] },
	{ along: [1, 0], across: [0, 1] },
	{ along: [0, -1], across: [1, 0] },
	{ along: [0, 1], across: [-1, 0] }
];

const LARGEST = 40;
const SMALLEST = 4;
const SHRINK = 0.88;

export function layout(
	arms: Halves[][],
	width: number,
	height: number,
	next: (Halves | null)[] = [null, null, null, null]
): Layout {
	// The main arms follow the longer side of the table.
	const portrait = height > width;
	const long = Math.max(width, height) / 2;
	const short = Math.min(width, height) / 2;

	let unit = Math.min(short / 5.5, LARGEST);
	for (;;) {
		const size = unit;
		const placed = arms.map((arm, i) => {
			const main = i < 2;
			const [reach, spread] = main ? [long, short] : [short, long];
			const path = snake(main, reach / size, spread / size);
			// A spare place per arm keeps the next tile from forcing a resize.
			const spare = next[i] ?? [0, 1];
			return place([...arm, spare], path, FRAMES[i], size, portrait);
		});
		if (placed.every((arm) => arm !== null) || unit <= SMALLEST) {
			return {
				unit,
				opening: { x: 0, y: 0, angle: portrait ? 0 : 90 },
				arms: placed.map((arm) => arm?.slice(0, -1) ?? []),
				next: placed.map((arm, i) => (next[i] && arm ? arm[arm.length - 1] : null))
			};
		}
		unit *= SHRINK;
	}
}

/** The cells an arm may use, in order, for a table this many units across. */
function snake(main: boolean, reach: number, spread: number): Cell[] {
	// Side arms leave from the ends of the opening double, half a unit further.
	const start = main ? 1 : 1.5;
	// Rows coming back stop short of the neighbouring arm.
	const near = main ? 2 : 1.5;
	const far = start + Math.floor(reach - 0.5 - start);
	const cells: Omit<Cell, 'straight'>[] = [];
	for (let along = start; along <= far; along++) cells.push({ along, across: 0 });
	// Rows are two apart, which leaves room for a double lying across each.
	if (far > near) {
		for (let row = 1; 2 * row + 1 <= spread; row++) {
			const [from, to, step] = row % 2 ? [far, near, -1] : [near, far, 1];
			cells.push({ along: from, across: 2 * row - 1 });
			for (let along = from; step * (to - along) >= 0; along += step) {
				cells.push({ along, across: 2 * row });
			}
		}
	}
	return cells.map((cell, i) => ({
		...cell,
		straight:
			cells[i + 1]?.across === cell.across && (i === 0 || cells[i - 1].across === cell.across)
	}));
}

/** Lays tiles along a path; `null` if they don't fit. */
function place(
	tiles: Halves[],
	path: Cell[],
	frame: { along: Vector; across: Vector },
	unit: number,
	portrait: boolean
): Placed[] | null {
	const placed: Placed[] = [];
	let i = 0;
	for (const [inner, outer] of tiles) {
		const from = path[i];
		const to = path[i + 1];
		if (!from || !to) return null;
		// Doubles lie across the row, except where the path is turning.
		const across = inner === outer && from.straight;
		const last = across ? from : to;
		const along = (from.along + last.along) / 2;
		const aside = (from.across + last.across) / 2;
		const spot = turn(combine(frame, along, aside), portrait);
		const heading = turn(
			combine(frame, to.along - from.along, to.across - from.across),
			portrait
		);
		const angle = (Math.atan2(heading[1], heading[0]) * 180) / Math.PI;
		placed.push({ x: spot[0] * unit, y: spot[1] * unit, angle: across ? angle + 90 : angle });
		i += across ? 1 : 2;
	}
	return placed;
}

function combine(frame: { along: Vector; across: Vector }, a: number, b: number): Vector {
	return [frame.along[0] * a + frame.across[0] * b, frame.along[1] * a + frame.across[1] * b];
}

function turn([x, y]: Vector, quarter: boolean): Vector {
	return quarter ? [-y, x] : [x, y];
}
