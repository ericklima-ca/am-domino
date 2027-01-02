import { beforeAll, expect, test } from 'bun:test';
import { transcript } from '../src/lib/transcript.ts';
import { Game, initSync } from '../src/lib/wasm/am_domino_wasm.js';

beforeAll(async () => {
	const wasm = new URL('../src/lib/wasm/am_domino_wasm_bg.wasm', import.meta.url);
	initSync({ module: await Bun.file(wasm).arrayBuffer() });
});

/** The example in NOTATION.md. */
const CODE = `am-domino 1
rules target=200 multiple=5 pass=20 galo=50 no-double=20 double-out=20 reshuffle=5 opening-scores=no
seed 7
66 61l 21l 32l 62r 33l 30l 64u 10l 41l 42l 22l 60d 54u 52u 20r 50r 40d 53r 43r x x x 44r
66 65l 52l
`;
const WORDS = `Dominó Amazonense, até 200 pontos
Nós: Você e Parceiro. Eles: Esquerda e Direita.
1-6: o 1 encostou e o 6 ficou na ponta.
* Não havia outra jogada.

RODADA 1
Você: 1-0 1-1 5-0 5-1 6-0 6-2 6-6
Esquerda: 3-1 3-3 4-0 4-1 5-4 6-1 6-5
Parceiro: 0-0 2-1 3-0 4-2 5-2 5-3 6-3
Direita: 2-0 2-2 3-2 4-3 4-4 5-5 6-4
1. Você 6-6* | Esquerda 6-1 | Parceiro 1-2 | Direita 2-3 (+15)
2. Você 6-2 (+5) | Esquerda 3-3 | Parceiro 3-0 | Direita 6-4
3. Você 0-1 | Esquerda 1-4 (+10) | Parceiro 4-2 na 4-1 | Direita 2-2 na 4-2 (+10)
4. Você 6-0* (+10) | Esquerda 4-5 | Parceiro 5-2 | Direita 2-0 na 6-2
5. Você 0-5* na 2-0 | Esquerda 0-4 (+15) | Parceiro 5-3* | Direita 3-4
6. Você passou | Esquerda passou | Parceiro passou (Eles +50 galo!) | Direita 4-4* na 4-3 (Nós +25 jogo fechado)
Jogo fechado: vocês tinham menos pontos na mão
Placar: Nós 40 × 100 Eles

RODADA 2
1. Você 6-6 | Esquerda 6-5 | Parceiro 5-2
Placar: Nós 40 × 100 Eles
`;

test('a match reads the way people would write it', () => {
	const game = Game.resume(CODE);
	expect(transcript(JSON.parse(game.history()), 200)).toBe(WORDS);
	expect(game.replay()).toBe(CODE);
});
