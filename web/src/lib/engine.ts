import init, { Game as Engine } from './wasm/am_domino_wasm.js';
import type { Halves } from './layout.ts';

/** What the page may show; mirrors `State` in crates/wasm. */
export interface State {
	status: 'playing' | 'roundOver' | 'matchOver';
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
	end:
		| { kind: 'out'; seat: number; double: boolean }
		| { kind: 'blocked'; winner: number | null }
		| null;
}

export type Reason = 'ends' | 'pass' | 'galo' | 'noDouble' | 'out' | 'doubleOut' | 'blocked';

export interface Step {
	seat: number;
	action: string;
	events: { team: number; points: number; reason: Reason }[];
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

	static start(): Game {
		const [seed] = crypto.getRandomValues(new BigUint64Array(1));
		return new Game(new Engine(seed));
	}

	/** Throws if `replay` isn't a valid match. */
	static resume(replay: string): Game {
		return new Game(Engine.resume(replay));
	}

	get replay(): string {
		return this.#engine.replay();
	}

	get state(): State {
		return JSON.parse(this.#engine.state());
	}

	play(action: string): Step {
		return JSON.parse(this.#engine.play(action));
	}

	botTurn(): Step {
		return JSON.parse(this.#engine.botTurn());
	}

	nextRound(): void {
		this.#engine.nextRound();
	}
}
