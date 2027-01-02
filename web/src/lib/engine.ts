import init, { Game as Engine } from './wasm/am_domino_wasm.js';
import type { Halves } from './layout.ts';

/** What the page may show; mirrors `State` in crates/wasm. */
export interface State {
	status: 'playing' | 'roundOver' | 'matchOver';
	/** Score that wins the match. */
	target: number;
	winner: number | null;
	round: number;
	turn: number;
	scores: [number, number];
	roundPoints: [number, number];
	hand: string[];
	handSizes: number[];
	opening: string | null;
	arms: Halves[][];
	/** The arm of each of those tiles, in the order they were played. */
	order: number[];
	open: (number | null)[];
	count: number;
	legal: string[];
	hands: string[][] | null;
	end: End | null;
}

export type End =
	| { kind: 'out'; seat: number; double: boolean }
	| { kind: 'blocked'; winner: number | null };

export type Reason = 'ends' | 'pass' | 'galo' | 'noDouble' | 'out' | 'doubleOut' | 'blocked';

export interface Scoring {
	team: number;
	points: number;
	reason: Reason;
}

export interface Step {
	seat: number;
	action: string;
	events: Scoring[];
}

/** A turn in the history; mirrors `Play` in crates/wasm. */
export interface Play {
	seat: number;
	/** Nothing for a pass. */
	tile: Halves | null;
	/** The tile it was joined to, if another end showed the same number. */
	on: string | null;
	/** Whether nothing else could be played. Only told once the round is over. */
	forced: boolean;
	events: Scoring[];
}

export interface Round {
	plays: Play[];
	/** Match score after the last of them. */
	scores: [number, number];
	/** The hands it began with, only once the round is over. */
	hands: string[][] | null;
	end: End | null;
}

/** A match in the WebAssembly engine, with typed results. */
export class Game {
	#engine: Engine;

	private constructor(engine: Engine) {
		this.#engine = engine;
	}

	/** Loads the engine; call once before anything else. */
	static async load(): Promise<void> {
		await init();
	}

	/** Starts a match won at `target` points. */
	static start(target: number): Game {
		const [seed] = crypto.getRandomValues(new BigUint64Array(1));
		return new Game(new Engine(seed, target));
	}

	/** Throws if `replay` isn't a valid match. */
	static resume(replay: string): Game {
		return new Game(Engine.resume(replay));
	}

	get replay(): string {
		return this.#engine.replay();
	}

	/** Every round so far, play by play. */
	get history(): Round[] {
		return JSON.parse(this.#engine.history());
	}

	get state(): State {
		return JSON.parse(this.#engine.state());
	}

	/** Plays `action` for whoever's turn it is. */
	play(action: string): Step {
		return JSON.parse(this.#engine.play(action));
	}

	nextRound(): void {
		this.#engine.nextRound();
	}
}
