import type { End, Reason } from './engine.ts';

/** Seat 0 is the person; play goes clockwise, so to their left. */
export const SEATS = ['Você', 'Esquerda', 'Parceiro', 'Direita'] as const;
export const TEAMS = ['Nós', 'Eles'] as const;

export const REASONS: Record<Reason, string> = {
	ends: 'pontas',
	pass: 'passe',
	galo: 'galo!',
	noDouble: 'saída sem carroça',
	out: 'batida',
	doubleOut: 'batida de carroça',
	blocked: 'jogo fechado'
};

/** How a round ended. */
export function ending(end: End): string {
	if (end.kind === 'blocked') {
		if (end.winner === null) return 'Jogo fechado e empatado: ninguém pontua';
		return `Jogo fechado: ${end.winner === 0 ? 'vocês tinham' : 'eles tinham'} menos pontos na mão`;
	}
	const who = ['Você', 'A jogadora da esquerda', 'Seu parceiro', 'O jogador da direita'][end.seat];
	return `${who} bateu${end.double ? ' de carroça' : ''}`;
}
