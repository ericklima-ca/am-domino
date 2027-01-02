<script lang="ts">
	import type { Table } from './table.svelte.ts';
	import { TEAMS } from './words.ts';

	let { table }: { table: Table } = $props();
</script>

<section class="score" aria-label="Placar">
	{#each TEAMS as team, i (team)}
		<div class={['team', { ours: i === 0 }]}>
			<span class="name">{team}</span>
			<strong>{table.state.scores[i]}</strong>
			<span class="bar"><span style:width="{Math.min(100, (100 * table.state.scores[i]) / table.state.target)}%"></span></span>
		</div>
	{/each}
</section>

<style>
	.score {
		display: flex;
		gap: 12px;
	}
	.team {
		--team: var(--them);
		flex: 1;
		display: grid;
		grid-template-columns: 1fr auto;
		align-items: baseline;
		column-gap: 8px;
	}
	.ours {
		--team: var(--us);
	}
	.name {
		font-size: 14px;
		font-weight: 600;
		color: var(--team);
	}
	strong {
		font-size: 24px;
		line-height: 1.1;
		font-variant-numeric: tabular-nums;
	}
	.bar {
		grid-column: 1 / -1;
		height: 4px;
		border-radius: 2px;
		background: var(--raised);
		overflow: hidden;
	}
	.bar span {
		display: block;
		height: 100%;
		background: var(--team);
		transition: width 0.5s ease;
	}
	@media (orientation: landscape) {
		.score {
			flex-direction: column;
			gap: 4px;
		}
		.team {
			flex: none;
		}
	}
</style>
