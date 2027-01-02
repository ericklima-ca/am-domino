import { beforeAll, expect, test } from 'bun:test';
import { initSync, Game } from '../src/lib/wasm/am_domino_wasm.js';
import type { State } from '../src/lib/engine.ts';
import { layout, type Halves, type Layout, type Placed } from '../src/lib/layout.ts';

beforeAll(async () => {
	const wasm = new URL('../src/lib/wasm/am_domino_wasm_bg.wasm', import.meta.url);
	initSync({ module: await Bun.file(wasm).arrayBuffer() });
});

/** The table's inner size on screens from a small phone to a desktop, both ways round. */
const TABLES = [
	[276, 253],
	[346, 319],
	[346, 477],
	[368, 539],
	[324, 174],
	[565, 244],
	[724, 622],
	[836, 265],
	[1440, 706],
	[500, 500]
];

/** Milliseconds the longer tests may take, on a slow machine. */
const SLOW = 30_000;

/** Edges of a tile in units, whichever way it lies. */
function edges({ x, y, angle }: Placed, unit: number) {
	const [w, h] = flat(angle) ? [1, 0.5] : [0.5, 1];
	return { left: x / unit - w, right: x / unit + w, top: y / unit - h, bottom: y / unit + h };
}

const flat = (angle: number) => Math.round(angle) % 180 === 0;

function overlap(a: ReturnType<typeof edges>, b: ReturnType<typeof edges>) {
	const gap = 1e-6;
	return (
		a.left < b.right - gap &&
		b.left < a.right - gap &&
		a.top < b.bottom - gap &&
		b.top < a.bottom - gap
	);
}

/** Where a tile's half sits, in units: 0 is the inner one. */
function half({ x, y, angle }: Placed, unit: number, which: 0 | 1) {
	const reach = which - 0.5;
	const radians = (angle * Math.PI) / 180;
	return { x: x / unit + reach * Math.cos(radians), y: y / unit + reach * Math.sin(radians) };
}

/** Everything a table must get right, with any tile shown where it could go next. */
function check(arms: Halves[][], order: number[], width: number, height: number) {
	const sides = arms[0].length > 0 && arms[1].length > 0;
	for (const spare of [[0, 1], [0, 0]] as Halves[]) {
		// A double can't follow another.
		const next = arms.map((arm, i) =>
			(i < 2 || sides) && !(spare[0] === spare[1] && isDouble(arm.at(-1) ?? [6, 6])) ? spare : null
		);
		const table = layout(arms, order, width, height, next);
		const shown = table.next.filter((spot) => spot !== null);
		expect(shown.length).toBe(next.filter((tile) => tile).length);
		const tiles = [table.opening, ...table.arms.flat()];
		expect(tiles.length).toBe(1 + order.length);
		const boxes = [...tiles, ...shown].map((tile) => edges(tile, table.unit));
		// One assertion for them all: millions of them take longer than the layouts.
		const outside = boxes.filter(
			(box) =>
				Math.max(-box.left, box.right) * table.unit > width / 2 + 0.01 ||
				Math.max(-box.top, box.bottom) * table.unit > height / 2 + 0.01
		);
		const overlapping = boxes.filter((box, i) =>
			boxes.slice(i + 1).some((other) => overlap(box, other))
		);
		expect({ outside, overlapping }).toEqual({ outside: [], overlapping: [] });
	}
	const { opening, arms: laid, unit } = layout(arms, order, width, height);
	for (const [i, arm] of laid.entries()) {
		for (const [j, tile] of arm.entries()) {
			const before = j === 0 ? opening : arm[j - 1];
			const doubles = [isDouble(j === 0 ? [6, 6] : arms[i][j - 1]), isDouble(arms[i][j])];
			// Joined halves are one unit apart, unless a double lies across.
			if (!doubles[0] && !doubles[1]) {
				const [a, b] = [half(before, unit, 1), half(tile, unit, 0)];
				expect(Math.hypot(a.x - b.x, a.y - b.y)).toBeCloseTo(1);
			}
			// Tiles lying the same way are end to end, never flat against each other.
			if (flat(before.angle) === flat(tile.angle)) {
				const [along, beside] = flat(tile.angle) ? (['x', 'y'] as const) : (['y', 'x'] as const);
				expect(tile[beside]).toBeCloseTo(before[beside]);
				expect(Math.abs(tile[along] - before[along]) / unit).toBeCloseTo(2);
			}
			// A double always lies across what it was played on.
			if (doubles[1]) expect(flat(before.angle)).not.toBe(flat(tile.angle));
		}
	}
	return unit;
}

const isDouble = ([a, b]: Halves) => a === b;

/** A place relative to the opening, in thousandths of a unit. */
function relative(opening: Placed, unit: number, { x, y, angle }: Placed) {
	// Adding 0 turns -0 into 0.
	return [(x - opening.x) / unit, (y - opening.y) / unit, angle].map((n) => Math.round(n * 1000) + 0);
}

/** Every tile's place: what must never change. */
function shape({ unit, opening, arms }: Layout) {
	return arms.map((arm) => arm.map((tile) => relative(opening, unit, tile)));
}

test('tiles of real matches never overlap, leave the table or come apart', () => {
	const units: number[][] = TABLES.map(() => []);
	for (let seed = 0n; seed < 60n; seed++) {
		const game = new Game(seed, 200);
		for (let turn = 0; ; turn++) {
			const state: State = JSON.parse(game.state());
			if (state.status === 'matchOver') break;
			if (state.opening) {
				// Every position at one size, and every finished table at all of them.
				const over = state.status === 'roundOver';
				for (const [at, [width, height]] of TABLES.entries()) {
					if (!over && at !== turn % TABLES.length) continue;
					const unit = check(state.arms, state.order, width, height);
					if (over) units[at].push(unit);
				}
			}
			if (state.status === 'roundOver') game.nextRound();
			else if (state.turn === 0) game.play(state.legal[turn % state.legal.length]);
			else game.play(game.botAction('heuristic'));
		}
	}
	// A tile is two units long; below this, pips are hard to read on a phone.
	expect(Math.min(...units.flat())).toBeGreaterThan(10);
	for (const [at, size] of TABLES.entries()) {
		const sorted = units[at].toSorted((a, b) => a - b).map(Math.round);
		console.log(
			`${size.join('x')}: half-tile when a round ends, smallest ${sorted[0]} px, usual ${sorted[sorted.length >> 1]} px`
		);
	}
}, SLOW);

test('a tile stays where it was laid, which is where it was shown', () => {
	for (let seed = 100n; seed < 120n; seed++) {
		const game = new Game(seed, 200);
		for (let turn = 0; ; turn++) {
			const { status, arms, order, turn: seat, legal }: State = JSON.parse(game.state());
			if (status === 'roundOver' || status === 'matchOver') {
				for (const size of TABLES) {
					const all = shape(layout(arms, order, size[0], size[1]));
					const count = [0, 0, 0, 0];
					for (const [n, arm] of order.entries()) {
						const before = count.map((length, i) => arms[i].slice(0, length));
						const next = arms.map((tiles, i) => (i === arm ? tiles[count[i]] : null));
						const table = layout(before, order.slice(0, n), size[0], size[1], next);
						const stays = all.map((tiles, i) => tiles.slice(0, count[i]));
						const shown = relative(table.opening, table.unit, table.next[arm]!);
						expect(JSON.stringify([shape(table), shown])).toBe(
							JSON.stringify([stays, all[arm][count[arm]]])
						);
						count[arm]++;
					}
				}
				if (status === 'matchOver') break;
				game.nextRound();
			} else if (seat === 0) game.play(legal[turn % legal.length]);
			else game.play(game.botAction('heuristic'));
		}
	}
}, SLOW);

test('an arm keeps straight while the table has room', () => {
	// Reported from a phone: this used to turn on top of the 3-3, half the table empty.
	const arm: Halves[] = [[6, 0], [0, 3], [3, 3], [3, 6]];
	const { opening, arms } = layout([arm, [], [], []], [0, 0, 0, 0], 386, 455);
	for (const { x } of arms[0]) expect(x).toBeCloseTo(opening.x);
});

test('even the longest possible arm fits', () => {
	// 27 tiles on one arm: every double-six tile but the opening one.
	const line = Array.from({ length: 27 }, (_, i): Halves => (i % 4 === 3 ? [1, 1] : [1, 2]));
	for (const [width, height] of TABLES) {
		for (const arm of [0, 1, 2, 3]) {
			// Side arms open once both main arms have a tile.
			const arms: Halves[][] = arm < 2 ? [[], [], [], []] : [[[6, 1]], [[6, 2]], [], []];
			const start = arm < 2 ? [] : [0, 1];
			arms[arm] = line.slice(start.length);
			check(arms, [...start, ...arms[arm].map(() => arm)], width, height);
		}
	}
});
