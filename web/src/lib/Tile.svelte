<!-- A tile lying on its side and centred on the origin, two units long: `a` on
     the left, `b` on the right. Place it inside an <svg>. -->
<svelte:options namespace="svg" />

<script lang="ts">
	let { a, b }: { a: number; b: number } = $props();

	const D = 0.26;
	const CORNERS = [
		[-D, -D],
		[D, D]
	];
	const PIPS: number[][][] = [
		[],
		[[0, 0]],
		CORNERS,
		[[0, 0], ...CORNERS],
		[...CORNERS, [-D, D], [D, -D]],
		[[0, 0], ...CORNERS, [-D, D], [D, -D]],
		[...CORNERS, [-D, D], [D, -D], [0, -D], [0, D]]
	];
</script>

<rect class="face" x="-0.97" y="-0.47" width="1.94" height="0.94" rx="0.13" />
<line class="bar" x1="0" x2="0" y1="-0.33" y2="0.33" />
{#each [a, b] as value, side (side)}
	{#each PIPS[value] as [x, y] (`${x} ${y}`)}
		<circle class="pip" cx={x + side - 0.5} cy={y} r="0.088" />
	{/each}
{/each}

<style>
	.face {
		fill: var(--tile);
		stroke: var(--tile-edge);
		stroke-width: 0.05;
	}
	.bar {
		stroke: var(--tile-edge);
		stroke-width: 0.05;
	}
	.pip {
		fill: var(--pip);
	}
</style>
