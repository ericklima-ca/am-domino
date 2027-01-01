<script lang="ts">
	import Scored from './Scored.svelte';
	import Tile from './Tile.svelte';
	import type { Table } from './table.svelte.ts';

	let { table }: { table: Table } = $props();

	const game = $derived(table.state);
	/** Taken from the state rather than the tap, so that the hand never reflows mid-turn. */
	const tiles = $derived(
		game.hand.map((tile) => ({ tile, fits: table.choosing && table.options(tile).length > 0 }))
	);
	const hint = $derived.by(() => {
		if (game.status !== 'playing') return '';
		if (table.selected) return 'Escolha a ponta na mesa';
		if (table.choosing) return game.opening ? 'Sua vez' : 'Sua vez: saia com uma carroça';
		if (game.turn === 0) return game.opening ? 'Você não tem pedra: passou' : 'Você não tem carroça';
		return '';
	});
</script>

<section class={['hand', { active: table.choosing }]} aria-label="Sua mão">
	<div class="line">
		{#if table.scored.length > 0 && !table.selected}
			<Scored {table} />
		{:else}
			<p>{hint}</p>
		{/if}
	</div>
	<div class="tiles">
		{#each tiles as { tile, fits } (tile)}
			<button
				class={{ fits, chosen: table.selected === tile }}
				disabled={!fits}
				aria-label="Pedra {tile[0]} e {tile[1]}"
				aria-pressed={table.selected === tile}
				onclick={() => table.tap(tile)}
			>
				<svg viewBox="-0.5 -1 1 2">
					<g transform="rotate(90)"><Tile a={Number(tile[0])} b={Number(tile[1])} /></g>
				</svg>
			</button>
		{/each}
	</div>
</section>

<style>
	.hand {
		display: grid;
		justify-items: center;
		gap: 2px;
	}
	.line {
		position: relative;
		width: 100%;
		height: 26px;
		text-align: center;
	}
	p {
		margin: 0;
		font-size: 14px;
		line-height: 26px;
		font-weight: 600;
		color: var(--us);
	}
	.tiles {
		display: flex;
		justify-content: center;
		width: 100%;
		height: var(--hand-height);
	}
	button {
		/* Seven always fit; the padding is part of the target, so there are no gaps to miss. */
		flex: 0 1 calc(var(--hand-height) / 2 + 2px);
		padding: 6px 3px 0;
		border: 0;
		background: none;
		cursor: pointer;
		transition:
			transform 0.15s ease,
			filter 0.2s ease;
	}
	svg {
		display: block;
		width: 100%;
		height: 100%;
	}
	button:disabled {
		cursor: default;
	}
	.active button:disabled {
		filter: brightness(0.5);
	}
	.fits:hover {
		transform: translateY(-4px);
	}
	.chosen,
	.chosen:hover {
		transform: translateY(-9px);
	}
</style>
