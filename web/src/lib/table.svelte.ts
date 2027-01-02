import { Game, type Scoring, type State, type Step } from './engine.ts';
import { keep } from './past.ts';
import { settings } from './settings.svelte.ts';
import { think } from './thinker.ts';

export interface Scored extends Scoring {
	id: number;
}

const SAVED = 'am-domino.match';

/** Pauses in milliseconds. A bot usually knows long before its pause is over. */
const PAUSE = [800, 1700] as const;
const READ_SCORE = 700;
const READ_LAST_TILE = 1400;
const SHOW_SCORE = 2800;

const wait = (ms: number) => new Promise((done) => setTimeout(done, ms));

/** The match on screen: paces the bots, and turns taps into plays. */
export class Table {
	state: State = $state.raw()!;
	/** A tile tapped while it fits in more than one place. */
	selected: string | null = $state(null);
	/** Seats whose last turn was a pass. */
	passed: boolean[] = $state([false, false, false, false]);
	scored: Scored[] = $state([]);
	/** The newest tile on the table, and who laid it. */
	last: { tile: string; seat: number } | null = $state(null);
	/** The result is shown a moment after the round ends. */
	showResult = $state(false);

	#game: Game;
	#run = 0;
	#ids = 0;

	constructor() {
		this.#game = load() ?? Game.start(settings.goal);
		this.state = this.#game.state;
		// From the deal on, so that reloading never changes the hand.
		this.#save();
		this.#advance();
	}

	/** Whether the person has a tile to choose. */
	get choosing(): boolean {
		const { status, turn, legal } = this.state;
		return status === 'playing' && turn === 0 && legal[0] !== 'x';
	}

	/** Plays `tile`, or selects it if the person must say where. */
	tap(tile: string): void {
		const options = this.options(tile);
		if (!this.choosing || options.length === 0) return;
		if (options.length === 1) this.play(options[0]);
		else this.selected = this.selected === tile ? null : tile;
	}

	options(tile: string): string[] {
		return this.state.legal.filter((action) => action.startsWith(tile));
	}

	play(action: string): void {
		if (!this.choosing) return;
		this.#show(this.#game.play(action));
		this.#advance();
	}

	nextRound(): void {
		this.#game.nextRound();
		this.#reset();
	}

	/** Starts afresh, keeping what was played of this match for the history. */
	newMatch(): void {
		const { history, state, replay } = this.#game;
		if (history[0].plays.length > 0) keep({ ended: Date.now(), scores: state.scores, replay });
		this.#game = Game.start(settings.goal);
		this.#reset();
	}

	/** The match so far, in the engine's notation. */
	get replay(): string {
		return this.#game.replay;
	}

	/** Holds the bots, so that nothing is played unseen. */
	pause(): void {
		this.#run++;
	}

	resume(): void {
		this.#advance();
	}

	#reset(): void {
		this.showResult = false;
		this.selected = null;
		this.passed = [false, false, false, false];
		this.scored = [];
		this.last = null;
		this.state = this.#game.state;
		this.#save();
		this.#advance();
	}

	/** Plays on until the person has to choose or the round is over. */
	async #advance(): Promise<void> {
		// A new match or round leaves any earlier run behind.
		const run = ++this.#run;
		while (!this.choosing) {
			const over = this.state.status !== 'playing';
			// Never depends on the hand: how long a bot takes must not be a tell.
			const pause = PAUSE[0] + Math.random() * (PAUSE[1] - PAUSE[0]);
			const reading = this.scored.length > 0 ? READ_SCORE : 0;
			const bot = !over && this.state.turn !== 0;
			const [action] = await Promise.all([
				bot ? think(this.#game.replay) : 'x',
				wait(over ? READ_LAST_TILE : pause + reading)
			]);
			if (run !== this.#run) return;
			if (over) {
				this.showResult = true;
				return;
			}
			this.#show(this.#game.play(action));
		}
	}

	#show(step: Step): void {
		this.selected = null;
		this.passed[step.seat] = step.action === 'x';
		if (step.action !== 'x') this.last = { tile: step.action.slice(0, 2), seat: step.seat };
		const scored = step.events.map((event) => ({ ...event, id: this.#ids++ }));
		// The newest score replaces what was there; it fades on its own if nothing does.
		this.scored = scored;
		if (scored.length > 0) {
			setTimeout(() => {
				if (this.scored[0]?.id === scored[0].id) this.scored = [];
			}, SHOW_SCORE);
		}
		this.state = this.#game.state;
		this.#save();
	}

	#save(): void {
		try {
			localStorage.setItem(SAVED, this.#game.replay);
		} catch {
			// Private browsing or a full disk: the match just won't survive a reload.
		}
	}
}

function load(): Game | null {
	try {
		const saved = localStorage.getItem(SAVED);
		return saved ? Game.resume(saved) : null;
	} catch {
		// Saved by another version, or damaged: start afresh.
		return null;
	}
}
