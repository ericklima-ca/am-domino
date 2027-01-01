<script lang="ts">
	import { SEATS, type Table } from './table.svelte.ts';

	let { table, seat }: { table: Table; seat: number } = $props();

	const game = $derived(table.state);
	const thinking = $derived(game.status === 'playing' && game.turn === seat);
</script>

<section class={['player', { thinking, ours: seat % 2 === 0 }]}>
	<h2>{SEATS[seat]}</h2>
	<div class="tiles" role="img" aria-label="{game.handSizes[seat]} pedras">
		{#each { length: game.handSizes[seat] }, i (i)}<span></span>{/each}
	</div>
	<p class="note" aria-live="polite">
		{#if thinking}
			<span class="dots" aria-label="pensando"><i></i><i></i><i></i></span>
		{:else if table.passed[seat]}
			<span class="passed">Passou</span>
		{/if}
	</p>
</section>

<style>
	.player {
		--team: var(--them);
		display: grid;
		justify-items: center;
		align-content: start;
		gap: 3px;
		padding: 5px 6px 4px;
		border: 2px solid transparent;
		border-radius: 12px;
		background: var(--raised);
		transition: border-color 0.2s;
	}
	.ours {
		--team: var(--us);
	}
	.thinking {
		border-color: var(--team);
	}
	h2 {
		margin: 0;
		font-size: 14px;
		font-weight: 600;
		color: var(--team);
	}
	p {
		margin: 0;
	}
	.tiles {
		display: flex;
		gap: 2px;
		height: 14px;
	}
	.tiles span {
		width: 7px;
		height: 14px;
		border-radius: 2px;
		background: var(--tile);
	}
	.note {
		display: grid;
		place-items: center;
		height: 20px;
		font-size: 13px;
	}
	.passed {
		padding: 0 8px;
		border-radius: 10px;
		background: #c8452f;
		color: #fff;
		font-weight: 600;
		animation: pop 0.25s ease-out;
	}
	@keyframes pop {
		from {
			transform: scale(0.4);
		}
	}
	.dots {
		display: flex;
		gap: 4px;
	}
	i {
		width: 6px;
		height: 6px;
		border-radius: 50%;
		background: var(--team);
		animation: think 0.9s ease-in-out infinite alternate;
	}
	i:nth-child(2) {
		animation-delay: 0.3s;
	}
	i:nth-child(3) {
		animation-delay: 0.6s;
	}
	@keyframes think {
		from {
			opacity: 0.2;
			transform: translateY(2px);
		}
	}
</style>
