<script lang="ts">
	import Board from '#lib/Board.svelte';
	import { Game } from '#lib/engine.ts';
	import Hand from '#lib/Hand.svelte';
	import Modal from '#lib/Modal.svelte';
	import Player from '#lib/Player.svelte';
	import Result from '#lib/Result.svelte';
	import Score from '#lib/Score.svelte';
	import { Table } from '#lib/table.svelte.ts';
	import { theme } from '#lib/theme.svelte.ts';

	const ready = Game.load().then(() => new Table());
	let asking = $state(false);

	$effect.pre(() => {
		const root = document.documentElement;
		root.dataset.mode = theme.dark ? 'dark' : 'light';
		// The browser's own bars take the colour of the room.
		const ground = getComputedStyle(root).getPropertyValue('--ground');
		document.querySelector('meta[name=theme-color]')?.setAttribute('content', ground.trim());
	});
</script>

{#await ready}
	<p class="status">Embaralhando…</p>
{:then table}
	<main>
		<h1>Dominó Amazonense</h1>
		<div class="score"><Score {table} /></div>
		<div class="menu">
			<button aria-label="Nova partida" onclick={() => (asking = true)}>Nova</button>
			<button
				class="theme"
				aria-label="Modo escuro"
				aria-pressed={theme.dark}
				title={theme.dark ? 'Desligar o modo escuro' : 'Ligar o modo escuro'}
				onclick={() => theme.toggle()}
			>
				<svg viewBox="0 0 24 24" aria-hidden="true">
					{#if theme.dark}
						<circle cx="12" cy="12" r="4.5" />
						<path d="M12 2v2.5M12 19.5V22M2 12h2.5M19.5 12H22M4.9 4.9l1.8 1.8M17.3 17.3l1.8 1.8M4.9 19.1l1.8-1.8M17.3 6.7l1.8-1.8" />
					{:else}
						<path d="M20 14.5A8.5 8.5 0 0 1 9.5 4 8.5 8.5 0 1 0 20 14.5Z" />
					{/if}
				</svg>
			</button>
		</div>
		<div class="left"><Player {table} seat={1} /></div>
		<div class="partner"><Player {table} seat={2} /></div>
		<div class="right"><Player {table} seat={3} /></div>
		<div class="table">
			<Board {table} />
		</div>
		<div class="hand"><Hand {table} /></div>
	</main>
	{#if table.showResult}
		<Result {table} />
	{:else if asking}
		<Modal title="Começar outra partida?" onclose={() => (asking = false)}>
			<p>A partida atual será perdida.</p>
			<div class="actions">
				<button onclick={() => (asking = false)}>Continuar jogando</button>
				<button
					class="main"
					onclick={() => {
						asking = false;
						table.newMatch();
					}}>Nova partida</button
				>
			</div>
		</Modal>
	{/if}
{:catch}
	<p class="status">Não foi possível abrir o jogo. Atualize a página ou o navegador.</p>
{/await}

<style>
	main {
		/* The table's far edge, where the names of those sitting behind it go. */
		--rim: 22px;
		--hand-height: clamp(70px, 12dvh, 104px);
		display: grid;
		gap: 8px;
		height: 100dvh;
		padding: calc(8px + env(safe-area-inset-top)) calc(8px + env(safe-area-inset-right))
			calc(8px + env(safe-area-inset-bottom)) calc(8px + env(safe-area-inset-left));
		grid-template: 'score score menu' auto 'left partner right' auto 'table table table' 1fr 'hand hand hand' auto / 1fr 1fr 1fr;
	}
	h1 {
		position: absolute;
		width: 1px;
		height: 1px;
		margin: 0;
		overflow: hidden;
		clip-path: inset(50%);
	}
	.score {
		grid-area: score;
	}
	.menu {
		grid-area: menu;
		display: flex;
		gap: 6px;
	}
	.left {
		grid-area: left;
	}
	.partner {
		grid-area: partner;
	}
	.right {
		grid-area: right;
	}
	.left,
	.partner,
	.right {
		z-index: 1;
		margin-bottom: calc(-8px - var(--rim));
	}
	.table {
		grid-area: table;
		position: relative;
		border: 6px solid var(--wood);
		border-block-width: var(--rim);
		border-radius: 18px;
		background: var(--table);
	}
	.hand {
		grid-area: hand;
	}
	.menu button {
		flex: 1;
		min-height: 44px;
		padding: 4px;
		border: 0;
		border-radius: 12px;
		background: var(--raised);
		font-size: 14px;
		cursor: pointer;
	}
	.menu .theme {
		flex: 0 0 44px;
		padding: 0;
	}
	.theme svg {
		display: block;
		width: 20px;
		margin: auto;
		fill: none;
		stroke: currentColor;
		stroke-width: 2;
		stroke-linecap: round;
		stroke-linejoin: round;
	}
	.status {
		display: grid;
		place-items: center;
		height: 100dvh;
		margin: 0;
		padding: 24px;
		text-align: center;
		color: var(--quiet);
	}
	@media (orientation: landscape) {
		main {
			--hand-height: clamp(66px, 17dvh, 124px);
			--side: clamp(92px, 13vw, 170px);
			grid-template:
				'score table partner' 1fr
				'left table right' 1fr
				'menu hand hand' auto / var(--side) 1fr var(--side);
		}
		.left,
		.partner,
		.right {
			min-height: 0;
			margin: 0;
		}
		.table {
			border-block-width: 6px;
		}
		.menu {
			align-self: end;
		}
		.hand {
			/* Centred under the table rather than in the space it has. */
			padding-right: calc(var(--side) + 8px);
		}
	}
	@media (orientation: landscape) and (min-height: 600px) {
		main {
			--side: clamp(120px, 15vw, 210px);
			grid-template:
				'score partner menu' auto
				'left table right' 1fr
				'hand hand hand' auto / var(--side) 1fr var(--side);
		}
		.partner {
			margin-bottom: calc(-8px - var(--rim));
		}
		.left,
		.right {
			align-self: center;
			height: min(100%, 320px);
		}
		.table {
			border-block-width: var(--rim);
		}
		.menu {
			align-self: start;
		}
		.hand {
			padding-right: 0;
		}
	}
</style>
