<script lang="ts">
	import type { Reason } from './engine.ts';
	import { TEAMS, type Table } from './table.svelte.ts';

	let { table }: { table: Table } = $props();

	const REASONS: Record<Reason, string> = {
		ends: 'pontas',
		pass: 'passe',
		galo: 'galo!',
		noDouble: 'saída sem carroça',
		out: 'batida',
		doubleOut: 'batida de carroça',
		blocked: 'jogo fechado'
	};
</script>

<div class="scored" aria-live="polite">
	{#each table.scored as { id, team, points, reason } (id)}
		<p class={{ ours: team === 0 }}>{TEAMS[team]} <strong>+{points}</strong> {REASONS[reason]}</p>
	{/each}
</div>

<style>
	.scored {
		/* Grows upwards over the table's edge when there's a lot to tell. */
		position: absolute;
		inset: auto 0 1px;
		display: flex;
		flex-wrap: wrap-reverse;
		justify-content: center;
		gap: 3px 6px;
		pointer-events: none;
	}
	p {
		margin: 0;
		padding: 0 11px;
		border-radius: 13px;
		background: var(--them);
		color: #10201b;
		font-size: 14px;
		line-height: 24px;
		animation: drop 0.3s ease-out;
	}
	.ours {
		background: var(--us);
	}
	strong {
		font-size: 17px;
	}
	@keyframes drop {
		from {
			transform: translateY(10px);
			opacity: 0;
		}
	}
</style>
