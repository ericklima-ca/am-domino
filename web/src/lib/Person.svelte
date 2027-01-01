<script module lang="ts">
	export type Mood = 'calm' | 'thinking' | 'passed' | 'glad';

	/** Everything that tells the three apart, by seat. The chair shows the team. */
	const LOOKS: Record<number, Record<string, string>> = {
		1: {
			skin: '#bd7c55',
			shade: '#96593a',
			hair: '#3a2620',
			shine: '#61443a',
			lip: '#a8323a',
			shirt: '#dd5a45',
			fold: '#b04031',
			legs: '#47658f',
			shin: '#47658f',
			chair: '#7cc8ee',
			edge: '#4a93ba'
		},
		2: {
			skin: '#8a5839',
			shade: '#663d26',
			hair: '#251b18',
			shine: '#44332d',
			lip: '#c07a5e',
			shirt: '#27897b',
			fold: '#1a655a',
			legs: '#b89c6c',
			shin: '#8a5839',
			chair: '#ffb13d',
			edge: '#d0831a'
		},
		3: {
			skin: '#d09a72',
			shade: '#aa744f',
			hair: '#d5d0c6',
			shine: '#eeeae2',
			lip: '#9c5344',
			shirt: '#8f3c55',
			fold: '#6c2a3e',
			legs: '#68707d',
			shin: '#d09a72',
			chair: '#7cc8ee',
			edge: '#4a93ba'
		}
	};
	const MOUTHS: Record<Mood, string> = {
		calm: 'M54.5 51.6 Q60 54 65.5 51.6',
		thinking: 'M56.5 52.4 Q60 51.2 64 52.8',
		passed: 'M54.5 53.4 Q60 50 65.5 53.4',
		glad: 'M53 50.4 Q60 52 67 50.4 Q65 57.5 60 57.5 Q55 57.5 53 50.4 Z'
	};
</script>

<script lang="ts">
	/** `mood` must only ever follow what everyone at the table can see. */
	let { seat, tiles, mood }: { seat: number; tiles: number; mood: Mood } = $props();

	const uid = $props.id();
	const look = $derived(LOOKS[seat]);
	/** Which way the table is: the players at the sides turn towards it. */
	const facing = $derived(seat === 1 ? 1 : seat === 3 ? -1 : 0);
	/** From the middle to each hand: they close in as the tiles go. */
	const reach = $derived(tiles * 3.8 + 4);
	const vars = $derived(
		Object.entries(look)
			.map(([name, colour]) => `--${name}:${colour}`)
			.join(';')
	);
</script>

{#snippet both(part: import('svelte').Snippet)}
	{@render part()}
	<g transform="matrix(-1 0 0 1 120 0)">{@render part()}</g>
{/snippet}

{#snippet slots()}
	<rect class="gap" x="25" y="49" width="4.6" height="54" rx="2.3" />
	<rect class="gap" x="34" y="46" width="4.6" height="57" rx="2.3" />
	<rect class="gap" x="43" y="44" width="4.6" height="59" rx="2.3" />
{/snippet}

{#snippet post()}
	<path class="edge" d="M29 118 L25 149 H31 L38 118 Z" />
	<path class="chair" d="M22 80 Q8 80 8 91 L4 156 H11.5 L16 97 Q16.5 91 22 91 Z" />
	<path class="edge" d="M14 96 L9.5 156 H11.5 L16 97 Q16.5 91 22 91 V89 Q14.5 89 14 96 Z" />
{/snippet}

{#snippet leg()}
	<path class="shin" d="M39.5 126 H53.5 L52.5 150 H41 Z" />
	<path class="shin" d="M37 155 Q37 148.5 46.5 148 Q55 148.5 55 155 Z" />
	<path class="sole" d="M35.5 154 H56.5 V157 H35.5 Z" />
	<path class="legs" d="M35 106 Q31 128 36.5 133 H56 Q60.5 130 60 106 Z" />
{/snippet}

{#snippet arm()}
	<path class="skinline" d="M34.5 77 Q23 92 28 98.5 Q33 103 {60 - reach} 97.5" />
	<path class="sleeve" d="M36 74.5 Q30.5 81 28.8 88" />
{/snippet}

{#snippet hand()}
	<ellipse class="skin" cx={60 - reach} cy="96.5" rx="5.4" ry="6" />
	<path class="crease" d="M{57 - reach} 94 h5 M{57 - reach} 97 h5" />
{/snippet}

{#snippet eye()}
	<ellipse class="white" cx="52" cy="37.5" rx="3.9" ry="2.9" />
	<path class="lid" d="M47.8 36.8 Q52 33 56.2 36.8" />
{/snippet}

{#snippet brow()}
	<path class="brow" d={mood === 'passed' ? 'M47.5 32 Q51.5 29.5 56 28.8' : 'M47.5 31 Q51.5 28 56 30.2'} />
{/snippet}

<svg viewBox="0 0 120 160" class={['person', mood]} style={vars} style:--delay="{-seat * 1.3}s">
	<clipPath id="{uid}-head"><path d="M43 34 Q43 15 60 15 Q77 15 77 34 Q77 50 69 56.5 Q60 61.5 51 56.5 Q43 50 43 34 Z" /></clipPath>

	<circle class="light" cx="60" cy="56" r="54" />
	<ellipse class="floor" cx="60" cy="156.5" rx="57" ry="3.5" />

	<path class="chair" d="M22 114 L17 52 Q17 38 31 35.5 Q60 30 89 35.5 Q103 38 103 52 L98 114 Z" />
	<path class="edge" d="M89 35.5 Q103 38 103 52 L98 114 H94 L99 53 Q99 41 89 35.5 Z" />
	{@render both(slots)}
	<path class="edge" d="M17 112 H103 L105 122 Q60 130 15 122 Z" />
	<path class="chair" d="M17 110 H103 L104.5 118 Q60 126 15.5 118 Z" />
	{@render both(post)}

	{#if seat === 1}
		<path class="hair" d="M41 30 Q37 10 60 10 Q83 10 79 30 Q81 42 86 52 Q90 66 82 76 Q74 78 70 66 H50 Q46 78 38 76 Q30 66 34 52 Q39 42 41 30 Z" />
	{/if}

	{@render both(leg)}
	<path class="neck" d="M52 48 H68 V64 Q60 71 52 64 Z" />
	<path class="shirt" d="M51 61.5 Q36 64 31.5 72 Q28.5 92 35 116 H85 Q91.5 92 88.5 72 Q84 64 69 61.5 Q60 72 51 61.5 Z" />
	<path class="fold" d="M73 62.3 Q84 64 88.5 72 Q91.5 92 85 116 H75 Q81 88 73 62.3 Z" />
	{#if seat === 2}
		<path class="fold" d="M51 61.5 L46 64 L55 74 L60 69.5 L65 74 L74 64 L69 61.5 Q60 72 51 61.5 Z" />
	{:else if seat === 3}
		<path class="seam" d="M60 68 V116" />
		<path class="fold" d="M51 61.5 L47 63 L53 73 L60 67.5 L67 73 L73 63 L69 61.5 Q60 72 51 61.5 Z" />
	{/if}

	<g class="head" style:--lean="{facing * 3}deg">
		<g transform="translate({-facing * 1.5} 0)">
			<ellipse class="skin" cx="43" cy="39" rx="3.6" ry="5.2" />
			<ellipse class="ear" cx="77" cy="39" rx="3.6" ry="5.2" />
			{#if seat === 1}
				<circle class="hoop" cx="42" cy="47.5" r="3.3" />
				<circle class="hoop" cx="78" cy="47.5" r="3.3" />
			{/if}
		</g>
		<g clip-path="url(#{uid}-head)">
			<rect class="skin" x="40" y="12" width="40" height="52" />
			<path class="shadow" d="M70 12 Q79 38 66 62 H82 V12 Z" />
			{#if seat === 2}
				<path
					class="hair"
					transform="translate({facing * 2} 0)"
					d="M41 36 Q45 47.5 52 48.5 Q60 45 68 48.5 Q75 47.5 79 36 V64 H41 Z"
				/>
			{/if}
		</g>

		<g transform="translate({facing * 3.5} 0)">
			<g class="eyes">
				{@render both(eye)}
				<g class="gaze" transform="translate({facing * 1.1} {mood === 'thinking' ? 1.2 : 0})">
					<circle cx="52" cy="37.5" r="2.1" />
					<circle cx="68" cy="37.5" r="2.1" />
				</g>
			</g>
			{@render both(brow)}
			<path class="nose" d="M60.5 38 Q58 44 57.3 46 Q60 48.3 63 46" />
			<path class={['mouth', { open: mood === 'glad' }]} d={MOUTHS[mood]} />
			{#if mood === 'glad'}<path class="teeth" d="M54 51 Q60 52.4 66 51 L65.3 53.3 Q60 54.5 54.7 53.3 Z" />{/if}
			{#if seat === 3}
				<path class="hair" d="M50.5 50 Q55 45.6 60 48.2 Q65 45.6 69.5 50 Q64 51.3 60 49.9 Q56 51.3 50.5 50 Z" />
				<path class="glasses" d="M57.3 37.5 Q60 35.8 62.7 37.5 M46.5 36.5 L43 35.5 M73.5 36.5 L77 35.5" />
				<circle class="glasses" cx="52" cy="37.8" r="5.5" />
				<circle class="glasses" cx="68" cy="37.8" r="5.5" />
			{/if}
		</g>

		{#if seat === 1}
			<path class="hair" d="M42 38 Q38 11 60 11 Q82 11 78 38 Q76 27 66 20.5 Q55 27 46 28 Q43 31 42 38 Z" />
			<path class="shine" d="M48 20 Q54 14.5 62 15" />
		{:else if seat === 2}
			<path class="hair" d="M42.3 36 Q38.5 11 60 11 Q81.5 11 77.7 36 Q76.5 26.5 72 22.5 Q60 19.5 48 22.5 Q43.5 26.5 42.3 36 Z" />
			<path class="shine" d="M49 16.5 Q55 13.5 62 14" />
		{:else}
			<path class="hair" d="M42.5 24 H47 L45.5 38 L42 36 Z M77.5 24 H73 L74.5 38 L78 36 Z" />
			<path class="straw" d="M44 21 Q44 4.5 60 4.5 Q76 4.5 76 21 Z" />
			<path class="band" d="M44 21 Q44 17.5 44.6 15 H75.4 Q76 17.5 76 21 Z" />
			<ellipse class="brim" cx="60" cy="22.5" rx="29" ry="5" />
			<ellipse class="straw" cx="60" cy="21" rx="29" ry="4.6" />
			<path class="band" d="M44 19.5 Q60 23.5 76 19.5 L76 17 Q60 20 44 17 Z" />
		{/if}
	</g>

	{@render both(arm)}
	<g class="tiles" role="img" aria-label="{tiles} {tiles === 1 ? 'pedra' : 'pedras'}">
		{#each { length: tiles }, i (i)}
			<rect x="56.3" y="81" width="7.4" height="17" rx="1.5" transform="rotate({(i - (tiles - 1) / 2) * 4.2} 60 195)" />
		{/each}
	</g>
	{@render both(hand)}
</svg>

<style>
	svg {
		display: block;
		width: 100%;
		height: 100%;
		opacity: var(--lit);
	}
	.light {
		fill: var(--halo);
	}
	.floor {
		fill: #0005;
	}
	.chair {
		fill: var(--chair);
	}
	.edge {
		fill: var(--edge);
	}
	.gap {
		fill: var(--halo-deep);
	}
	.hair {
		fill: var(--hair);
	}
	.skin {
		fill: var(--skin);
	}
	.ear,
	.neck {
		fill: var(--shade);
	}
	.shadow {
		fill: var(--shade);
		opacity: 0.55;
	}
	.shirt {
		fill: var(--shirt);
	}
	.fold {
		fill: var(--fold);
	}
	.legs {
		fill: var(--legs);
	}
	.shin {
		fill: var(--shin);
	}
	.sole {
		fill: #1c1a18;
	}
	.skinline,
	.sleeve,
	.shine,
	.seam,
	.crease,
	.brow,
	.lid,
	.nose,
	.mouth,
	.glasses,
	.hoop {
		fill: none;
		stroke-linecap: round;
		stroke-linejoin: round;
	}
	.skinline {
		stroke: var(--skin);
		stroke-width: 8.5;
	}
	.sleeve {
		stroke: var(--shirt);
		stroke-width: 12;
	}
	.shine {
		stroke: var(--shine);
		stroke-width: 2.4;
	}
	.seam {
		stroke: var(--fold);
		stroke-width: 1.4;
	}
	.crease {
		stroke: var(--shade);
		stroke-width: 0.9;
	}
	.white {
		fill: #fffaf0;
	}
	.gaze {
		fill: #24160f;
	}
	.lid {
		stroke: #24160f;
		stroke-width: 1.2;
	}
	.brow {
		stroke: var(--hair);
		stroke-width: 2;
	}
	.nose {
		stroke: var(--shade);
		stroke-width: 1.5;
	}
	.mouth {
		stroke: var(--lip);
		stroke-width: 1.8;
	}
	.open {
		fill: #6d1f22;
	}
	.teeth {
		fill: #fffaf0;
	}
	.glasses {
		stroke: #2a2724;
		stroke-width: 1.2;
	}
	.hoop {
		stroke: #f2c14e;
		stroke-width: 1.3;
	}
	.straw {
		fill: #e6c883;
	}
	.brim {
		fill: #b89350;
	}
	.band {
		fill: #6b4226;
	}
	.tiles rect {
		fill: var(--tile);
		stroke: var(--tile-back-edge);
		stroke-width: 0.9;
	}
	.head {
		transform-origin: 60px 60px;
		transition: transform 0.35s ease;
	}
	.thinking .head {
		transform: translateY(1.5px) rotate(var(--lean));
		animation: ponder 1.6s ease-in-out infinite alternate;
	}
	.passed .head {
		transform: translateY(1.5px);
	}
	.glad .head {
		animation: nod 0.35s ease-in-out 4 alternate;
	}
	.eyes {
		transform-origin: 60px 38px;
		animation: blink 4.7s var(--delay) infinite;
	}
	@keyframes ponder {
		to {
			transform: translateY(2.5px) rotate(calc(var(--lean) - 4deg));
		}
	}
	@keyframes nod {
		to {
			transform: translateY(-2px);
		}
	}
	@keyframes blink {
		0%,
		95%,
		100% {
			transform: none;
		}
		97.5% {
			transform: scaleY(0.1);
		}
	}
</style>
