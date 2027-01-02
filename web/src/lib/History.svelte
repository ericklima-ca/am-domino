<script lang="ts">
	import { copy } from './copy.ts';
	import { Game } from './engine.ts';
	import Modal from './Modal.svelte';
	import { past } from './past.ts';
	import type { Table } from './table.svelte.ts';
	import { dashed, FORCED, HOW_TO_READ, laps, marked, named, transcript } from './transcript.ts';
	import { ending, REASONS, SEATS, TEAMS } from './words.ts';

	let { table, onclose }: { table: Table; onclose: () => void } = $props();

	const earlier = past();
	/** Which match: the current one, or a place in `earlier`. */
	let chosen: number | null = $state(null);
	let raw = $state(false);
	let said = $state('');
	let sheet: HTMLElement;

	const replay = $derived(chosen === null ? table.replay : earlier[chosen].replay);
	const match = $derived.by(() => {
		try {
			const game = Game.resume(replay);
			return { rounds: game.history, target: game.state.target };
		} catch {
			// Saved under rules this version doesn't know; its text is still there.
			return null;
		}
	});

	$effect(() => {
		// The latest plays are what people look for in a match they are playing.
		sheet.scrollTop = chosen === null && !raw ? sheet.scrollHeight : 0;
	});

	async function oncopy() {
		const text = raw || !match ? replay : transcript(match.rounds, match.target);
		said = (await copy(text, sheet)) ? 'Copiado!' : 'Não deu para copiar';
		setTimeout(() => (said = ''), 2000);
	}

	function when(ended: number): string {
		return new Date(ended).toLocaleString('pt-BR', {
			day: 'numeric',
			month: 'short',
			hour: '2-digit',
			minute: '2-digit'
		});
	}
</script>

<Modal title="Jogadas" tall {onclose}>
	<div class="bar">
		<div class="views" role="group" aria-label="Formato">
			<button aria-pressed={!raw} onclick={() => (raw = false)}>Para ler</button>
			<button aria-pressed={raw} onclick={() => (raw = true)}>Código</button>
		</div>
		{#if earlier.length > 0}
			<select aria-label="Partida" bind:value={chosen}>
				<option value={null}>Partida atual</option>
				{#each earlier as { ended, scores }, i (i)}
					<option value={i}>{when(ended)}: {scores[0]} × {scores[1]}</option>
				{/each}
			</select>
		{/if}
	</div>
	<!-- svelte-ignore a11y_no_noninteractive_tabindex (so that the arrow keys scroll it) -->
	<div class="sheet" tabindex="0" role="region" aria-label="Lista de jogadas" bind:this={sheet}>
		{#if raw || !match}
			<pre>{replay}</pre>
		{:else}
			<p class="note">
				{HOW_TO_READ}
				{#if match.rounds.some(({ plays }) => plays.some(marked))}{FORCED}{/if}
			</p>
			{#each match.rounds as { plays, scores, hands, end }, i (i)}
				<section>
					<h3>Rodada {i + 1}</h3>
					{#if hands}
						<ul>
							{#each hands as hand, seat (seat)}
								<li class={{ ours: seat % 2 === 0 }}>
									<span class="seat">{SEATS[seat]}</span>
									{hand.map(dashed).join(' ')}
								</li>
							{/each}
						</ul>
					{/if}
					{#if plays.length > 0}
						<table>
							<thead>
								<tr>
									<td></td>
									{#each SEATS as seat, s (seat)}
										<th class={['seat', { ours: s % 2 === 0 }]}>{seat}</th>
									{/each}
								</tr>
							</thead>
							<tbody>
								{#each laps(plays) as lap, n (n)}
									<tr>
										<th>{n + 1}</th>
										{#each lap as play, seat (seat)}
											<td>
												{#if play}
													<span class={{ pass: !play.tile }}>{named(play)}</span
													>{#if marked(play)}*{/if}
													{#if play.on}<small>na {dashed(play.on)}</small>{/if}
													{#each play.events as { team, points, reason }, e (e)}
														<small class={['points', { ours: team === 0 }]}>
															<b>+{points}</b>
															{#if reason !== 'ends'}{REASONS[reason]}{/if}
														</small>
													{/each}
												{/if}
											</td>
										{/each}
									</tr>
								{/each}
							</tbody>
						</table>
					{/if}
					<p class="end">
						{#if end}{ending(end)}<br />{/if}
						{TEAMS[0]} <b>{scores[0]} × {scores[1]}</b>
						{TEAMS[1]}
					</p>
				</section>
			{/each}
		{/if}
	</div>
	<div class="actions">
		<button onclick={onclose}>Fechar</button>
		<button class="main" aria-live="polite" onclick={oncopy}>{said || 'Copiar'}</button>
	</div>
</Modal>

<style>
	.bar {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
		margin: 6px 0 10px;
	}
	.views {
		flex: 1 0 170px;
		display: flex;
		padding: 3px;
		border-radius: 12px;
		background: var(--ground);
	}
	.views button {
		flex: 1;
		min-height: 38px;
		border: 0;
		border-radius: 9px;
		background: none;
		color: var(--quiet);
		cursor: pointer;
	}
	.views [aria-pressed='true'] {
		background: var(--raised);
		color: var(--ink);
		font-weight: 600;
	}
	select {
		flex: 1 1 150px;
		min-height: 44px;
		padding: 0 8px;
		border: 0;
		border-radius: 12px;
		background: var(--ground);
		color: var(--ink);
		font: inherit;
	}
	.sheet {
		flex: 1 1 auto;
		min-height: 0;
		overflow-y: auto;
		overscroll-behavior: contain;
		margin: 0 -8px;
		padding: 0 8px;
		user-select: text;
		-webkit-user-select: text;
	}
	pre {
		margin: 0;
		padding: 10px 12px;
		border-radius: 10px;
		background: var(--ground);
		font-size: 13px;
		white-space: pre-wrap;
		overflow-wrap: break-word;
	}
	.note {
		margin: 0;
		font-size: 13px;
		color: var(--quiet);
	}
	h3 {
		margin: 16px 0 4px;
		font-size: 17px;
	}
	ul {
		margin: 0 0 8px;
		padding: 0;
		list-style: none;
		font-size: 13px;
		font-variant-numeric: tabular-nums;
		word-spacing: 3px;
	}
	.seat {
		color: var(--them);
	}
	li .seat {
		display: inline-block;
		width: 62px;
	}
	.ours .seat,
	.seat.ours {
		color: var(--us);
	}
	table {
		width: 100%;
		border-collapse: collapse;
		table-layout: fixed;
		font-variant-numeric: tabular-nums;
	}
	th {
		font-size: 12px;
		font-weight: 600;
		text-align: left;
	}
	thead td,
	tbody th {
		width: 22px;
		color: var(--quiet);
		font-weight: 400;
	}
	td,
	tbody th {
		padding: 4px 2px 4px 0;
		vertical-align: baseline;
	}
	tbody tr {
		border-top: 1px solid #ffffff1c;
	}
	.pass {
		font-size: 13px;
		color: var(--quiet);
	}
	small {
		display: block;
		font-size: 12px;
		line-height: 1.25;
		color: var(--quiet);
	}
	.points {
		color: var(--them);
	}
	.points.ours {
		color: var(--us);
	}
	.end {
		margin: 6px 0 0;
		font-size: 14px;
		color: var(--quiet);
	}
	.end b {
		color: var(--ink);
	}
</style>
