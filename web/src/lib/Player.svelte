<script lang="ts">
	import Person, { type Mood } from './Person.svelte';
	import type { Table } from './table.svelte.ts';
	import { SEATS } from './words.ts';

	let { table, seat }: { table: Table; seat: number } = $props();

	const game = $derived(table.state);
	const thinking = $derived(game.status === 'playing' && game.turn === seat);
	// Only what the whole table can see: a face must never give a hand away.
	const mood = $derived.by((): Mood => {
		if (table.scored.some(({ team }) => team === seat % 2)) return 'glad';
		if (thinking) return 'thinking';
		return table.passed[seat] ? 'passed' : 'calm';
	});
</script>

<section class={['player', `seat${seat}`, { thinking, ours: seat % 2 === 0 }]}>
	<div class="figure">
		<Person {seat} {mood} tiles={game.handSizes[seat]} />
		<p class="says" aria-live="polite">
			{#if thinking}
				<span class="bubble dots" aria-label="pensando"><i></i><i></i><i></i></span>
			{:else if table.passed[seat]}
				<span class="bubble passed">Passo!</span>
			{/if}
		</p>
	</div>
	<h2><span>{SEATS[seat]}</span></h2>
</section>

<style>
	.player {
		--team: var(--them);
		display: grid;
		justify-items: center;
		pointer-events: none;
	}
	.ours {
		--team: var(--us);
	}
	/* Sitting behind the far edge of the table, which hides their legs. */
	.figure {
		position: relative;
		width: min(100%, 156px);
		aspect-ratio: 120 / 106;
	}
	.figure > :global(svg) {
		/* Out of the flow, so that the hidden legs take no space. */
		position: absolute;
		height: auto;
		aspect-ratio: 120 / 160;
		clip-path: inset(0 0 33.75% 0);
	}
	h2 {
		margin: 0;
		font-size: 14px;
		font-weight: 600;
		line-height: 22px;
		color: var(--team);
	}
	h2 span {
		display: block;
		padding: 0 9px;
		border-radius: 11px;
		transition:
			background 0.2s,
			color 0.2s;
	}
	.thinking h2 span {
		background: var(--team);
		color: #10201b;
	}
	.says {
		/* Beside the head, but never as far as the next seat. */
		--from: min(62%, 100% - 50px);
		position: absolute;
		top: 0;
		left: var(--from);
		margin: 0;
	}
	.seat3 .says {
		right: var(--from);
		left: auto;
	}
	.bubble {
		display: flex;
		align-items: center;
		height: 22px;
		padding: 0 6px;
		border-radius: 11px 11px 11px 2px;
		background: var(--paper);
		color: var(--pass);
		font-size: 12px;
		font-weight: 700;
		white-space: nowrap;
		transform-origin: 0 100%;
		animation: pop 0.25s ease-out;
	}
	.seat3 .bubble {
		border-radius: 11px 11px 2px 11px;
		transform-origin: 100% 100%;
	}
	@keyframes pop {
		from {
			transform: scale(0.4);
		}
	}
	.dots {
		gap: 4px;
	}
	i {
		width: 6px;
		height: 6px;
		border-radius: 50%;
		background: #2b3b35;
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
	@media (orientation: landscape) {
		/* Beside the table there is room for the whole chair. */
		.player {
			grid-template-rows: minmax(0, 1fr) auto;
			height: 100%;
		}
		.figure {
			width: auto;
			max-width: 100%;
			height: 100%;
			aspect-ratio: 120 / 160;
		}
		.figure > :global(svg) {
			height: 100%;
			clip-path: none;
		}
		.says {
			--from: 62%;
		}
	}
	@media (orientation: landscape) and (max-height: 599.98px) {
		/* Here the partner sits at the right edge of the screen too. */
		.seat2 .says {
			right: var(--from);
			left: auto;
		}
		.seat2 .bubble {
			border-radius: 11px 11px 2px 11px;
			transform-origin: 100% 100%;
		}
	}
	@media (orientation: landscape) and (min-height: 600px) {
		.seat2 .figure {
			width: 156px;
			height: auto;
			aspect-ratio: 120 / 106;
		}
		.seat2 .figure > :global(svg) {
			height: auto;
			clip-path: inset(0 0 33.75% 0);
		}
	}
</style>
