import { beforeAll, expect, test } from 'bun:test';
import { initSync, Game } from '../src/lib/wasm/am_domino_wasm.js';
import type { State } from '../src/lib/engine.ts';
import { layout, type Halves, type Placed } from '../src/lib/layout.ts';

beforeAll(async () => {
	const wasm = new URL('../src/lib/wasm/am_domino_wasm_bg.wasm', import.meta.url);
	initSync({ module: await Bun.file(wasm).arrayBuffer() });
});

/** The table's inner size on screens from a small phone to a desktop, both ways round. */
const TABLES = [
	[276, 269],
	[346, 335],
	[346, 493],
	[324, 174],
	[565, 244],
	[724, 638],
	[836, 281],
	[1440, 722],
	[500, 500]
];

/** Edges of a tile in units, whichever way it lies. */
function edges({ x, y, angle }: Placed, unit: number) {
	const flat = Math.round(angle) % 180 === 0;
	const [w, h] = flat ? [1, 0.5] : [0.5, 1];
	return { left: x / unit - w, right: x / unit + w, top: y / unit - h, bottom: y / unit + h };
}

function overlap(a: ReturnType<typeof edges>, b: ReturnType<typeof edges>) {
	const gap = 1e-6;
	return (
		a.left < b.right - gap &&
		b.left < a.right - gap &&
		a.top < b.bottom - gap &&
		b.top < a.bottom - gap
	);
}

/** Where a tile's half sits, in pixels: 0 is the inner one. */
function half({ x, y, angle }: Placed, unit: number, which: 0 | 1) {
	const reach = (which - 0.5) * unit;
	const radians = (angle * Math.PI) / 180;
	return { x: x + reach * Math.cos(radians), y: y + reach * Math.sin(radians) };
}

function check(arms: Halves[][], width: number, height: number) {
	const next = arms.map((): Halves => [0, 1]);
	const table = layout(arms, width, height, next);
	const tiles = [table.opening, ...table.arms.flat(), ...table.next.map((spot) => spot!)];
	expect(tiles.length).toBe(1 + arms.flat().length + 4);
	const boxes = tiles.map((tile) => edges(tile, table.unit));
	for (const [i, box] of boxes.entries()) {
		expect(Math.max(-box.left, box.right) * table.unit).toBeLessThanOrEqual(width / 2 + 0.01);
		expect(Math.max(-box.top, box.bottom) * table.unit).toBeLessThanOrEqual(height / 2 + 0.01);
		for (const other of boxes.slice(i + 1)) expect(overlap(box, other)).toBe(false);
	}
	// Joined halves of neighbours are one unit apart, unless a double lies across.
	for (const [i, arm] of arms.entries()) {
		for (let j = 1; j < arm.length; j++) {
			if (arm[j][0] === arm[j][1] || arm[j - 1][0] === arm[j - 1][1]) continue;
			const a = half(table.arms[i][j - 1], table.unit, 1);
			const b = half(table.arms[i][j], table.unit, 0);
			expect(Math.hypot(a.x - b.x, a.y - b.y) / table.unit).toBeCloseTo(1);
		}
	}
	return table.unit;
}

test('tiles of real matches never overlap, leave the table or come apart', () => {
	const smallest = TABLES.map(() => Infinity);
	for (let seed = 0n; seed < 60n; seed++) {
		const game = new Game(seed);
		for (let turn = 0; ; turn++) {
			const state: State = JSON.parse(game.state());
			if (state.status === 'matchOver') break;
			if (state.opening) {
				// One size per position keeps the test quick; all sizes get their share.
				const at = turn % TABLES.length;
				const [width, height] = TABLES[at];
				smallest[at] = Math.min(smallest[at], check(state.arms, width, height));
			}
			if (state.status === 'roundOver') game.nextRound();
			else if (state.turn === 0) game.play(state.legal[turn % state.legal.length]);
			else game.botTurn();
		}
	}
	// A tile is two units long; below this, pips are hard to read on a phone.
	expect(Math.min(...smallest)).toBeGreaterThan(10);
	console.log('smallest half-tile in pixels:', smallest.map(Math.round).join(', '));
});

test('even the longest possible arm fits', () => {
	// 27 tiles on one arm: every double-six tile but the opening one.
	const line = Array.from({ length: 27 }, (_, i): Halves => (i % 4 === 3 ? [1, 1] : [1, 2]));
	for (const [width, height] of TABLES) {
		for (let arm = 0; arm < 4; arm++) {
			check([0, 1, 2, 3].map((i) => (i === arm ? line : [])), width, height);
		}
	}
});

test('adding a tile moves nothing unless the table shrinks', () => {
	const arm: Halves[] = [];
	let before = layout([arm, [], [], []], 374, 560);
	for (let i = 0; i < 20; i++) {
		arm.push(i % 5 === 2 ? [3, 3] : [3, 4]);
		const after = layout([arm, [], [], []], 374, 560);
		if (after.unit === before.unit) expect(after.arms[0].slice(0, i)).toEqual(before.arms[0]);
		before = after;
	}
});
