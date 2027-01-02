/** A match that gave way to a new one. */
export interface Past {
	/** When, in milliseconds since 1970. */
	ended: number;
	scores: [number, number];
	replay: string;
}

const SAVED = 'am-domino.past';
const KEPT = 20;

/** Earlier matches, the latest first. */
export function past(): Past[] {
	try {
		return JSON.parse(localStorage.getItem(SAVED) ?? '[]');
	} catch {
		return [];
	}
}

export function keep(match: Past): void {
	try {
		localStorage.setItem(SAVED, JSON.stringify([match, ...past()].slice(0, KEPT)));
	} catch {
		// Private browsing or a full disk: this match just won't be in the list.
	}
}
