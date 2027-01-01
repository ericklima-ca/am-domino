<script lang="ts">
	import { layout, type Halves, type Placed } from './layout.ts';
	import Tile from './Tile.svelte';
	import type { Table } from './table.svelte.ts';

	let { table }: { table: Table } = $props();

	const ARMS = 'lrud';
	let width = $state(0);
	let height = $state(0);

	const game = $derived(table.state);
	/** For each arm, the selected tile turned the way it would be laid there. */
	const next = $derived(
		game.open.map((inner, arm): Halves | null => {
			const tile = table.selected;
			if (inner === null || !tile || !game.legal.includes(tile + ARMS[arm])) return null;
			const [a, b] = halves(tile);
			return a === inner ? [a, b] : [b, a];
		})
	);
	const places = $derived(width && height ? layout(game.arms, game.order, width, height, next) : null);

	function halves(tile: string): Halves {
		return [Number(tile[0]), Number(tile[1])];
	}

	function at({ x, y, angle }: Placed, unit: number): string {
		return `translate(${x}px, ${y}px) rotate(${angle}deg) scale(${unit})`;
	}

	/** Marks the newest tile in the colour of whoever laid it. */
	function mark(a: number, b: number): string | null {
		const last = table.last;
		if (!last || last.tile !== `${Math.max(a, b)}${Math.min(a, b)}`) return null;
		return last.seat % 2 === 0 ? 'ours' : 'theirs';
	}

	function onkeydown(event: KeyboardEvent, action: string) {
		if (event.key !== 'Enter' && event.key !== ' ') return;
		event.preventDefault();
		table.play(action);
	}
</script>

{#snippet laid(a: number, b: number)}
	<Tile {a} {b} />
	{const by = $derived(mark(a, b))}
	{#if by}<rect class={['mark', by]} x="-0.97" y="-0.47" width="1.94" height="0.94" rx="0.13" />{/if}
{/snippet}

<div class="board" bind:clientWidth={width} bind:clientHeight={height}>
	{#if places}
		<svg viewBox="{-width / 2} {-height / 2} {width} {height}" {width} {height}>
			{#if game.opening}
				<g class="tile" style:transform={at(places.opening, places.unit)}>
					<g class="laid">{@render laid(Number(game.opening[0]), Number(game.opening[1]))}</g>
				</g>
			{/if}
			{#each game.arms as arm, i (i)}
				{#each arm as [a, b], j (`${a}${b}`)}
					<g class="tile" style:transform={at(places.arms[i][j], places.unit)}>
						<g class="laid">{@render laid(a, b)}</g>
					</g>
				{/each}
			{/each}
			{#each places.next as spot, i (i)}
				{#if spot && next[i]}
					<g
						class="spot"
						style:transform={at(spot, places.unit)}
						role="button"
						tabindex="0"
						aria-label="Jogar aqui, no {next[i][0]}"
						onclick={() => table.play(table.selected + ARMS[i])}
						onkeydown={(event) => onkeydown(event, table.selected + ARMS[i])}
					>
						<rect class="reach" x="-1.3" y="-0.95" width="2.6" height="1.9" />
						<Tile a={next[i][0]} b={next[i][1]} />
						<rect class="ring" x="-1" y="-0.5" width="2" height="1" rx="0.15" />
					</g>
				{/if}
			{/each}
		</svg>
	{/if}
	{#if game.opening}
		<p class="count">Pontas <strong>{game.count}</strong></p>
	{/if}
</div>

<style>
	.board {
		position: absolute;
		inset: 8px;
	}
	svg {
		display: block;
		overflow: visible;
	}
	.tile {
		transition: transform 0.45s ease;
	}
	.laid {
		animation: lay 0.32s ease-out;
	}
	@keyframes lay {
		from {
			transform: scale(1.7);
			opacity: 0;
		}
	}
	.mark {
		fill: none;
		stroke: var(--them);
		stroke-width: 0.11;
	}
	.mark.ours {
		stroke: var(--us);
	}
	.spot {
		cursor: pointer;
		outline: none;
	}
	.spot > :global(:not(.ring)) {
		opacity: 0.7;
	}
	.reach {
		fill: transparent;
	}
	.ring {
		fill: none;
		stroke: var(--us);
		stroke-width: 0.1;
		animation: pulse 1.2s ease-in-out infinite alternate;
	}
	.spot:focus-visible .ring {
		stroke: var(--ink);
		stroke-width: 0.16;
	}
	@keyframes pulse {
		to {
			opacity: 0.45;
		}
	}
	.count {
		/* On the table's near edge, where no tile can cover it. */
		position: absolute;
		inset: auto 0 calc(-8px - var(--rim));
		margin: 0;
		text-align: center;
		line-height: var(--rim);
		font-size: 13px;
		color: var(--quiet);
		pointer-events: none;
	}
	.count strong {
		color: var(--ink);
		font-size: 17px;
		font-variant-numeric: tabular-nums;
	}
	@media (orientation: landscape) and (max-height: 599.98px) {
		/* Height is scarce: beside the hints, just below the table. */
		.count {
			inset: auto auto -48px 0;
			line-height: 26px;
		}
	}
</style>
