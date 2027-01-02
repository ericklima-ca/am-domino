<script lang="ts">
	import type { Snippet } from 'svelte';

	let {
		title,
		tall = false,
		onclose,
		children
	}: {
		title: string;
		/** As high as the screen allows, for content that scrolls by itself. */
		tall?: boolean;
		/** Without it, Escape does nothing. */
		onclose?: () => void;
		children: Snippet;
	} = $props();

	function open(dialog: HTMLDialogElement) {
		dialog.showModal();
	}

	function oncancel(event: Event) {
		event.preventDefault();
		onclose?.();
	}
</script>

<dialog class={{ tall }} aria-label={title} {oncancel} {@attach open}>
	<!-- Focus starts here, so that a tall dialog opens at its top. -->
	<h2 tabindex="-1" autofocus>{title}</h2>
	{@render children()}
</dialog>

<style>
	dialog {
		width: min(440px, calc(100vw - 24px));
		max-height: calc(100dvh - 16px);
		padding: 18px 20px;
		overflow-y: auto;
		border: 0;
		border-radius: 18px;
		background: var(--raised);
		color: var(--ink);
		box-shadow: 0 12px 50px #0009;
		animation: rise 0.25s ease-out;
	}
	.tall[open] {
		display: flex;
		flex-direction: column;
		height: calc(100dvh - 16px);
		overflow: hidden;
	}
	@media (orientation: landscape) and (max-height: 480px) {
		dialog {
			width: min(680px, calc(100vw - 24px));
			padding: 12px 20px;
		}
		dialog :global(.actions) {
			margin-top: 8px;
		}
	}
	dialog::backdrop {
		background: #0a1411b0;
	}
	h2 {
		outline: none;
		margin: 0 0 4px;
		font-size: 24px;
		line-height: 1.15;
	}
	dialog :global(.actions) {
		display: flex;
		gap: 10px;
		margin-top: 16px;
	}
	dialog :global(.actions button) {
		flex: 1;
		min-height: 48px;
		border: 2px solid var(--us);
		border-radius: 12px;
		background: none;
		font-weight: 600;
		cursor: pointer;
	}
	dialog :global(.actions .main) {
		background: var(--us);
		color: #20170a;
	}
	@keyframes rise {
		from {
			transform: translateY(20px);
			opacity: 0;
		}
	}
</style>
