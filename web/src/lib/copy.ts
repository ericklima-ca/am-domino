/**
 * Copies `text`, and says whether it worked. Where the browser keeps the
 * clipboard to itself, it copies from a field put in `near` for a moment, which
 * must be inside any open dialog.
 */
export async function copy(text: string, near: HTMLElement): Promise<boolean> {
	try {
		await navigator.clipboard.writeText(text);
		return true;
	} catch {
		const focused = document.activeElement;
		const field = document.createElement('textarea');
		field.value = text;
		field.readOnly = true;
		field.style.cssText = 'position: fixed; top: 0; opacity: 0; user-select: text; -webkit-user-select: text';
		near.append(field);
		field.select();
		const copied = document.execCommand('copy');
		field.remove();
		if (focused instanceof HTMLElement) focused.focus({ preventScroll: true });
		return copied;
	}
}
