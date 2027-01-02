<script lang="ts">
	import Modal from './Modal.svelte';
	import Tile from './Tile.svelte';
	import type { Table } from './table.svelte.ts';
	import { ending, SEATS, TEAMS } from './words.ts';

	let { table, onhistory }: { table: Table; onhistory: () => void } = $props();

	const game = $derived(table.state);
	const over = $derived(game.status === 'matchOver');
	const title = $derived(
		over ? (game.winner === 0 ? 'Vocês venceram!' : 'Eles venceram') : `Fim da rodada ${game.round}`
	);

	const pips = (hand: string[]) =>
		hand.reduce((sum, tile) => sum + Number(tile[0]) + Number(tile[1]), 0);
</script>

<Modal {title}>
	<p class="ending">{game.end && ending(game.end)}</p>
	<div class="details">
	<table>
		<thead>
			<tr><td></td><th>Nesta rodada</th><th>Placar até {game.target}</th></tr>
		</thead>
		<tbody>
			{#each TEAMS as team, i (team)}
				<tr class={{ ours: i === 0 }}>
					<th>{team}</th>
					<td>+{game.roundPoints[i]}</td>
					<td><strong>{game.scores[i]}</strong></td>
				</tr>
			{/each}
		</tbody>
	</table>
	<ul>
		{#each game.hands ?? [] as hand, seat (seat)}
			<li class={{ ours: seat % 2 === 0 }}>
				<span class="seat">{SEATS[seat]}</span>
				<span class="tiles">
					{#each hand as tile (tile)}
						<svg viewBox="-1 -0.5 2 1" role="img" aria-label="{tile[0]} e {tile[1]}">
							<Tile a={Number(tile[0])} b={Number(tile[1])} />
						</svg>
					{:else}
						bateu
					{/each}
				</span>
				<span class="pips">{pips(hand)}</span>
			</li>
		{/each}
	</ul>
	</div>
	<div class="actions">
		<button onclick={onhistory}>Ver jogadas</button>
		{#if over}
			<button class="main" onclick={() => table.newMatch()}>Nova partida</button>
		{:else}
			<button class="main" onclick={() => table.nextRound()}>Próxima rodada</button>
		{/if}
	</div>
</Modal>

<style>
	.ending {
		margin: 0 0 12px;
		color: var(--quiet);
	}
	table {
		width: 100%;
		border-collapse: collapse;
		font-variant-numeric: tabular-nums;
	}
	thead th {
		font-size: 13px;
		font-weight: 400;
		color: var(--quiet);
	}
	th:not(:first-child),
	td {
		text-align: right;
	}
	tbody th {
		text-align: left;
		color: var(--them);
	}
	tbody .ours th {
		color: var(--us);
	}
	tbody td {
		font-size: 17px;
	}
	strong {
		font-size: 24px;
	}
	.details {
		display: grid;
		gap: 12px;
	}
	ul {
		margin: 0;
		padding: 0;
		list-style: none;
	}
	li {
		display: grid;
		grid-template-columns: 74px 1fr auto;
		align-items: center;
		gap: 8px;
		min-height: 30px;
		padding: 4px 0;
		border-top: 1px solid #ffffff1c;
		font-size: 14px;
	}
	.seat {
		color: var(--them);
	}
	.ours .seat {
		color: var(--us);
	}
	.tiles {
		display: flex;
		flex-wrap: wrap;
		gap: 3px;
		color: var(--quiet);
	}
	.tiles svg {
		width: 40px;
		height: 20px;
	}
	@media (orientation: landscape) and (max-height: 480px) {
		.ending {
			margin-bottom: 6px;
		}
		.details {
			grid-template-columns: 2fr 3fr;
			align-items: start;
			gap: 24px;
		}
		li {
			grid-template-columns: 66px 1fr auto;
			min-height: 26px;
			padding: 2px 0;
		}
		li:first-child {
			border: 0;
		}
	}
	.pips {
		min-width: 2ch;
		text-align: right;
		font-variant-numeric: tabular-nums;
	}
</style>
