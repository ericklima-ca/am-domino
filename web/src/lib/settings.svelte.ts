const SAVED = 'am-domino.goal';

/** The scores a match may be played to. */
export const GOAL = { least: 50, most: 1000, usual: 200, step: 50 };

/** What the person has chosen for their next matches. */
class Settings {
	#goal = $state(load());

	get goal(): number {
		return this.#goal;
	}

	/** Takes the nearest score that can be reached: everything scores in fives. */
	set goal(points: number) {
		const fives = Number.isFinite(points) ? Math.round(points / 5) * 5 : GOAL.usual;
		this.#goal = Math.min(GOAL.most, Math.max(GOAL.least, fives));
		try {
			localStorage.setItem(SAVED, String(this.#goal));
		} catch {
			// Private browsing: the choice lasts until the page is closed.
		}
	}
}

function load(): number {
	try {
		const goal = Number(localStorage.getItem(SAVED));
		return goal >= GOAL.least && goal <= GOAL.most ? goal : GOAL.usual;
	} catch {
		return GOAL.usual;
	}
}

export const settings = new Settings();
