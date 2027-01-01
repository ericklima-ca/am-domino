<script lang="ts">
	import '../app.css';
	import type { Snippet } from 'svelte';

	let { children }: { children: Snippet } = $props();

	// A new release has taken over from the one this page came from. The match is
	// saved after every move, so it goes on where it was.
	const worker = navigator.serviceWorker as ServiceWorkerContainer | undefined;
	if (worker?.controller) {
		worker.addEventListener('controllerchange', () => location.reload(), { once: true });
		// Looks for one now, before the person gets going, not whenever the browser would.
		worker.ready.then((registration) => registration.update()).catch(() => {});
	}
</script>

{@render children()}
