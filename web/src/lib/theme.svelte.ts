const SAVED = 'am-domino.dark';

/** Dark mode: follows the device until the person chooses otherwise. */
class Theme {
	#device = matchMedia('(prefers-color-scheme: dark)');
	#deviceDark = $state(this.#device.matches);
	#chosen: boolean | null = $state(load());

	constructor() {
		this.#device.addEventListener('change', ({ matches }) => (this.#deviceDark = matches));
	}

	get dark(): boolean {
		return this.#chosen ?? this.#deviceDark;
	}

	toggle(): void {
		const dark = !this.dark;
		// Choosing what the device says anyway goes back to following it.
		this.#chosen = dark === this.#deviceDark ? null : dark;
		try {
			if (this.#chosen === null) localStorage.removeItem(SAVED);
			else localStorage.setItem(SAVED, String(dark));
		} catch {
			// Private browsing: the choice lasts until the page is closed.
		}
	}
}

function load(): boolean | null {
	try {
		const saved = localStorage.getItem(SAVED);
		return saved === null ? null : saved === 'true';
	} catch {
		return null;
	}
}

export const theme = new Theme();
