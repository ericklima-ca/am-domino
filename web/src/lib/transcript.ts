import type { Play, Round } from './engine.ts';
import { ending, REASONS, SEATS, TEAMS } from './words.ts';

export const HOW_TO_READ = '1-6: o 1 encostou e o 6 ficou na ponta.';
export const FORCED = '* Não havia outra jogada.';

/** One row per trip around the table, with a place for each seat. */
export function laps(plays: Play[]): (Play | null)[][] {
	const rows: (Play | null)[][] = [];
	plays.forEach((play, i) => {
		if (i === 0 || play.seat === 0) rows.push([null, null, null, null]);
		rows[rows.length - 1][play.seat] = play;
	});
	return rows;
}

/** What was played, without where or what it scored. */
export function named({ tile, events }: Play): string {
	if (tile) return tile.join('-');
	return events.some(({ reason }) => reason === 'noDouble') ? 'sem carroça' : 'passou';
}

/** A tile as people write it. */
export function dashed(tile: string): string {
	return `${tile[0]}-${tile[1]}`;
}

/** The whole match in words, to read or to paste anywhere. */
export function transcript(rounds: Round[], target: number): string {
	const lines = [
		`Dominó Amazonense, até ${target} pontos`,
		`${TEAMS[0]}: ${SEATS[0]} e ${SEATS[2]}. ${TEAMS[1]}: ${SEATS[1]} e ${SEATS[3]}.`,
		HOW_TO_READ
	];
	if (rounds.some(({ plays }) => plays.some(marked))) lines.push(FORCED);
	rounds.forEach(({ plays, scores, hands, end }, i) => {
		lines.push('', `RODADA ${i + 1}`);
		hands?.forEach((hand, seat) => lines.push(`${SEATS[seat]}: ${hand.map(dashed).join(' ')}`));
		laps(plays).forEach((lap, n) => {
			lines.push(`${n + 1}. ${lap.filter((play) => play !== null).map(told).join(' | ')}`);
		});
		if (end) lines.push(ending(end));
		lines.push(`Placar: ${TEAMS[0]} ${scores[0]} × ${scores[1]} ${TEAMS[1]}`);
	});
	return lines.join('\n') + '\n';
}

function told(play: Play): string {
	const points = play.events.map(({ team, points, reason }) =>
		team === play.seat % 2 && reason === 'ends' ? `+${points}` : `${TEAMS[team]} +${points} ${REASONS[reason]}`
	);
	const on = play.on ? ` na ${dashed(play.on)}` : '';
	const scored = points.length > 0 ? ` (${points.join(', ')})` : '';
	return `${SEATS[play.seat]} ${named(play)}${marked(play) ? '*' : ''}${on}${scored}`;
}

/** Passing is never a choice, so only tiles are marked. */
export function marked({ tile, forced }: Play): boolean {
	return forced && tile !== null;
}
