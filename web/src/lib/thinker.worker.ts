import init, { Game } from './wasm/am_domino_wasm.js';

// Answers each match it is sent with what the bot whose turn it is would play,
// or with null if anything goes wrong.
const ready = init();

addEventListener('message', async ({ data, ports: [port] }: MessageEvent<string>) => {
	try {
		await ready;
		const game = Game.resume(data);
		port.postMessage(game.botAction('search'));
		game.free();
	} catch {
		port.postMessage(null);
	}
});
