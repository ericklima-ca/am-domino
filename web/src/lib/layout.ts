/**
 * Places the tiles on a table of any shape, the way people lay them.
 *
 * Tiles are laid in the order they were played, each depending only on those
 * before it, so the chain never rearranges: the view slides, and zooms out a
 * step when it must. An arm keeps straight while there is room for it, doubles
 * always lie across it, and it turns only out of the side of a tile's last half
 * or the end of a double, so that no tile ever lies flat against the one before.
 *
 * Distances are in units of half a tile, from the opening double. Each arm
 * turns the same way round, like a pinwheel, and so keeps to its own quarter of
 * the table, where its rows are at least two apart: arms can never collide.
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

interface Box {
	left: number;
	top: number;
	right: number;
	bottom: number;
}

/** In an arm's own frame: away from the opening, to its turning side, or back. */
type Heading = 'out' | 'aside' | 'back';
const HEADINGS: Record<Heading, Vector> = { out: [1, 0], aside: [0, 1], back: [-1, 0] };

/** How a tile joins the one before. */
type Joint = 'straight' | 'end' | 'side';

/** Where an arm has got to. */
interface Tip {
	/** Centre of the last half, or of the last double. */
	at: Vector;
	heading: Heading;
	double: boolean;
	/** Every tile of the arm so far, in its own frame. */
	boxes: Box[];
}

/** A tile laid at a tip, and the tip after it. */
interface Laid {
	centre: Vector;
	tip: Tip;
}

/** Direction each arm leaves in, and the side it turns to. */
const FRAMES: { out: Vector; aside: Vector }[] = [
	{ out: [-1, 0], aside: [0, -1] },
	{ out: [1, 0], aside: [0, 1] },
	{ out: [0, -1], aside: [1, 0] },
	{ out: [0, 1], aside: [-1, 0] }
];

/** Tiles start at most this large, and never smaller than the table needs. */
const LARGEST = 40;
const SHORT_SIDE = 11;
/** Each step zooms out by this much: small, so that no change is a jolt. */
const STEP = 0.96;
/** Room every arm can count on: one tile and then a double. */
const RESERVED: Box = { left: -3.5, top: -4, right: 3.5, bottom: 4 };

/**
 * `order` lists the arm of each tile in the order they were played. `next` are
 * tiles to show where they would be laid.
 */
export function layout(
	arms: Halves[][],
	order: number[],
	width: number,
	height: number,
	next: (Halves | null)[] = [null, null, null, null]
): Layout {
	// The main arms follow the longer side of the table.
	const portrait = height > width;
	const long = Math.max(width, height);
	const short = Math.min(width, height);
	const largest = Math.min(short / SHORT_SIDE, LARGEST);
	const unitAt = (step: number) => largest * STEP ** step;
	const room = (pixels: number, step: number) => pixels / unitAt(step);
	/** How far to zoom out for a box to fit on the table. */
	const stepFor = (box: Box, from: number) => {
		let step = from;
		while (
			box.right - box.left > room(long, step) ||
			box.bottom - box.top > room(short, step)
		) {
			step++;
		}
		return step;
	};

	// Side arms leave from the ends of the opening double, half a unit further.
	const tips: Tip[] = FRAMES.map((_, arm) => ({
		at: [arm < 2 ? 0 : 0.5, 0],
		heading: 'out',
		double: arm < 2,
		boxes: []
	}));
	/** The ways on from each tip, which only change for the arm just played on. */
	const choices = tips.map(ways);
	const laid: Laid[][] = [[], [], [], []];
	let covered: Box = { left: -0.5, top: -1, right: 0.5, bottom: 1 };
	let step = 0;
	let eye: Vector = [0, 0];

	/** How each open arm would go on with a tile that isn't a double. */
	const look = (): (Laid | null)[] => {
		const open = tips.map(
			(_, arm) => arm < 2 || (tips[0].boxes.length > 0 && tips[1].boxes.length > 0)
		);
		const plan: (Laid | null)[] = [null, null, null, null];
		let taken = join(covered, RESERVED);
		let seen = covered;
		// When there isn't room for all to go straight, those that have gone furthest turn.
		const far = (arm: number) => Math.max(Math.abs(tips[arm].at[0]), tips[arm].at[1]);
		for (const arm of [0, 1, 2, 3].filter((arm) => open[arm]).sort((a, b) => far(a) - far(b))) {
			let best = Infinity;
			let box = taken;
			for (const way of choices[arm]) {
				const room = join(taken, framedBox(last(way), arm));
				const needs = stepFor(room, step);
				if (needs < best) [best, box, plan[arm]] = [needs, room, way];
			}
			taken = box;
			seen = join(seen, framedBox(last(plan[arm]!), arm));
		}
		const needs = stepFor(taken, step);
		if (needs !== step || !within(seen, needs)) eye = middle(taken);
		step = needs;
		return plan;
	};

	/** Whether all of a box is in view. */
	const within = (box: Box, step: number) =>
		box.left >= eye[0] - room(long, step) / 2 &&
		box.right <= eye[0] + room(long, step) / 2 &&
		box.top >= eye[1] - room(short, step) / 2 &&
		box.bottom <= eye[1] + room(short, step) / 2;

	const settle = (arm: number, [inner, outer]: Halves): Laid =>
		inner === outer ? lay(tips[arm], 'straight', tips[arm].heading, true) : plan[arm]!;

	let plan = look();
	for (const arm of order) {
		const tile = settle(arm, arms[arm][laid[arm].length]);
		laid[arm].push(tile);
		tips[arm] = tile.tip;
		choices[arm] = ways(tile.tip);
		covered = join(covered, framedBox(last(tile), arm));
		plan = look();
	}

	// A tile to show may need more room than was planned for: doubles go straight on.
	const shown = next.map((tile, arm) => (tile && plan[arm] ? settle(arm, tile) : null));
	const all = shown.reduce(
		(box, tile, arm) => (tile ? join(box, framedBox(last(tile), arm)) : box),
		covered
	);
	const fits = stepFor(all, step);
	if (fits !== step || !within(all, fits)) eye = middle(all);
	const unit = unitAt(fits);

	const show = ({ centre, tip }: Laid, arm: number): Placed => {
		const [x, y] = framed(centre, arm);
		const [dx, dy] = turned(framed(HEADINGS[tip.heading], arm), portrait);
		const [left, top] = turned([x - eye[0], y - eye[1]], portrait);
		const angle = (Math.atan2(dy, dx) * 180) / Math.PI;
		return { x: left * unit, y: top * unit, angle: tip.double ? angle + 90 : angle };
	};
	const [x, y] = turned([-eye[0], -eye[1]], portrait);
	return {
		unit,
		opening: { x: x * unit, y: y * unit, angle: portrait ? 0 : 90 },
		arms: laid.map((tiles, arm) => tiles.map((tile) => show(tile, arm))),
		next: shown.map((tile, arm) => tile && show(tile, arm))
	};
}

/** The ways on from a tip for a tile that isn't a double, in order of preference. */
function ways(tip: Tip): Laid[] {
	// A double may come next, which can't turn, and the arm must not end there.
	const straight = ({ tip }: Laid) => lay(tip, 'straight', tip.heading, true);
	return turns(tip).filter((laid) => {
		const double = straight(laid);
		return clear(double) && turns(double.tip).some((after) => clear(straight(after)));
	});
}

const TURNS: Record<Heading, Heading[]> = { out: ['aside'], aside: ['back', 'out'], back: ['aside'] };

function turns(tip: Tip): Laid[] {
	const straight = lay(tip, 'straight', tip.heading, false);
	if (tip.boxes.length === 0) return [straight];
	const corners = TURNS[tip.heading].flatMap((heading) => {
		const side = lay(tip, 'side', heading, false);
		// Across the end of a double, a tile would lie flat against it.
		return tip.double ? [side] : [lay(tip, 'end', heading, false), side];
	});
	// Rows follow one another closely: an arm that has turned comes back at once.
	return (tip.heading === 'aside' ? [...corners, straight] : [straight, ...corners]).filter(clear);
}

/** Whether the newest tile keeps to its arm's quarter and off the arm's other tiles. */
function clear({ tip }: Laid): boolean {
	const box = tip.boxes[tip.boxes.length - 1];
	if (box.top < -1 || (box.left < 1 && box.bottom > 1)) return false;
	return tip.boxes.every((other) => other === box || !touches(box, other));
}

function touches(a: Box, b: Box): boolean {
	return a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom;
}

const last = ({ tip }: Laid): Box => tip.boxes[tip.boxes.length - 1];

/** Lays a tile at a tip, in the arm's own frame. */
function lay(tip: Tip, joint: Joint, heading: Heading, double: boolean): Laid {
	const on = HEADINGS[tip.heading];
	const to = HEADINGS[heading];
	// A corner goes across the last half's end, or out of its side; a double's side is further.
	const gap = joint === 'end' ? -0.5 : joint === 'side' && tip.double ? 1 : 0.5;
	const start: Vector = joint === 'end' ? [tip.at[0] + on[0], tip.at[1] + on[1]] : tip.at;
	const ahead = (distance: number): Vector => [
		start[0] + to[0] * distance,
		start[1] + to[1] * distance
	];
	const centre = ahead(gap + (double ? 0.5 : 1));
	const [lengthwise, sideways] = double ? [0.5, 1] : [1, 0.5];
	const w = to[0] !== 0 ? lengthwise : sideways;
	const h = to[0] !== 0 ? sideways : lengthwise;
	const box = {
		left: centre[0] - w,
		top: centre[1] - h,
		right: centre[0] + w,
		bottom: centre[1] + h
	};
	return {
		centre,
		tip: { at: double ? centre : ahead(gap + 1.5), heading, double, boxes: [...tip.boxes, box] }
	};
}

/** A box from an arm's own frame on the table. */
function framedBox(box: Box, arm: number): Box {
	const a = framed([box.left, box.top], arm);
	const b = framed([box.right, box.bottom], arm);
	return {
		left: Math.min(a[0], b[0]),
		top: Math.min(a[1], b[1]),
		right: Math.max(a[0], b[0]),
		bottom: Math.max(a[1], b[1])
	};
}

function middle({ left, top, right, bottom }: Box): Vector {
	return [(left + right) / 2, (top + bottom) / 2];
}

function framed([a, b]: Vector, arm: number): Vector {
	const { out, aside } = FRAMES[arm];
	return [out[0] * a + aside[0] * b, out[1] * a + aside[1] * b];
}

function turned([x, y]: Vector, quarter: boolean): Vector {
	return quarter ? [-y, x] : [x, y];
}

function join(a: Box, b: Box): Box {
	return {
		left: Math.min(a.left, b.left),
		top: Math.min(a.top, b.top),
		right: Math.max(a.right, b.right),
		bottom: Math.max(a.bottom, b.bottom)
	};
}
