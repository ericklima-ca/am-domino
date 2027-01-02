<script lang="ts">
	import Modal from './Modal.svelte';
	import { GOAL, settings } from './settings.svelte.ts';
	import type { Table } from './table.svelte.ts';
	import { theme } from './theme.svelte.ts';

	let { table, onclose }: { table: Table; onclose: () => void } = $props();

	const current = $derived(table.state.target);

	function ongoal(event: Event & { currentTarget: HTMLInputElement }) {
		settings.goal = event.currentTarget.valueAsNumber;
		// It may have been brought into range.
		event.currentTarget.value = String(settings.goal);
	}
</script>

<Modal title="Ajustes" {onclose}>
	<div class="row">
		<label for="goal">Pontos para vencer</label>
		<div class="stepper">
			<button
				aria-label="Menos {GOAL.step}"
				disabled={settings.goal <= GOAL.least}
				onclick={() => (settings.goal -= GOAL.step)}>−</button
			>
			<input
				id="goal"
				type="number"
				inputmode="numeric"
				min={GOAL.least}
				max={GOAL.most}
				step="5"
				value={settings.goal}
				onchange={ongoal}
			/>
			<button
				aria-label="Mais {GOAL.step}"
				disabled={settings.goal >= GOAL.most}
				onclick={() => (settings.goal += GOAL.step)}>+</button
			>
		</div>
	</div>
	<p aria-live="polite">
		{#if settings.goal === current}
			A partida atual também vai até {current}.
		{:else}
			Vale a partir da próxima partida. A atual vai até {current}.
		{/if}
	</p>
	<div class="row">
		<span id="dark">Modo escuro</span>
		<button
			class="switch"
			role="switch"
			aria-checked={theme.dark}
			aria-labelledby="dark"
			onclick={() => theme.toggle()}><span></span></button
		>
	</div>
	<div class="actions">
		<button
			onclick={() => {
				table.newMatch();
				onclose();
			}}>Nova partida</button
		>
		<button class="main" onclick={onclose}>Voltar ao jogo</button>
	</div>
</Modal>

<style>
	.row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		min-height: 48px;
		margin-top: 8px;
	}
	.stepper {
		display: flex;
		border-radius: 12px;
		background: var(--ground);
	}
	.stepper button {
		flex: none;
		width: 48px;
		min-height: 48px;
		border: 0;
		border-radius: 12px;
		background: none;
		font-size: 24px;
		cursor: pointer;
	}
	.stepper button:disabled {
		opacity: 0.35;
		cursor: default;
	}
	input {
		width: 64px;
		border: 0;
		background: none;
		color: var(--ink);
		font: inherit;
		font-size: 20px;
		font-weight: 700;
		font-variant-numeric: tabular-nums;
		text-align: center;
		appearance: textfield;
		user-select: text;
		-webkit-user-select: text;
	}
	input::-webkit-inner-spin-button {
		appearance: none;
	}
	p {
		margin: 4px 0 0;
		font-size: 14px;
		color: var(--quiet);
	}
	.switch {
		width: 60px;
		height: 44px;
		padding: 6px 2px;
		border: 0;
		background: none;
		cursor: pointer;
	}
	.switch span {
		display: block;
		height: 32px;
		padding: 3px;
		border-radius: 16px;
		background: var(--ground);
		transition: background 0.2s;
	}
	.switch span::after {
		content: '';
		display: block;
		width: 26px;
		height: 26px;
		border-radius: 50%;
		background: var(--quiet);
		transition: transform 0.2s;
	}
	.switch[aria-checked='true'] span {
		background: var(--us);
	}
	.switch[aria-checked='true'] span::after {
		background: #20170a;
		transform: translateX(24px);
	}
</style>
