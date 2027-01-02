import { Game } from './wasm/am_domino_wasm.js';

// The bots think on a thread of their own, so that the page never stutters.
let worker: Worker | undefined;
const failed = new Promise<null>((done) => {
	try {
		worker = new Worker(new URL('./thinker.worker.ts', import.meta.url), { type: 'module' });
		worker.addEventListener('error', () => done(null));
	} catch {
		done(null);
	}
});

/** What the bot whose turn it is plays in this match. */
export async function think(replay: string): Promise<string> {
	const answer = await Promise.race([failed, ask(replay)]);
	if (answer !== null) return answer;
	// No worker here, so think on this thread.
	const game = Game.resume(replay);
	const action = game.botAction('search');
	game.free();
	return action;
}

function ask(replay: string): Promise<string | null> {
	return new Promise((done) => {
		const { port1, port2 } = new MessageChannel();
		port1.onmessage = ({ data }) => done(data);
		worker?.postMessage(replay, [port2]);
	});
}
