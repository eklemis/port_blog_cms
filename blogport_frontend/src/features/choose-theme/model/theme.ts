/**
 * The theme, in its three states — Screen / Account 68:146: "Three states, not
 * two — System follows your OS and is the default."
 *
 * Kept in `localStorage.theme`, because that is what app.html reads before
 * first paint; a choice stored anywhere else would be applied after the page
 * had already flashed the old one. The apply step here is that script's twin,
 * run when someone chooses rather than when a page loads.
 *
 * Per browser, deliberately: the API has no theme field, and a dark console on
 * a laptop says nothing about a phone read in the sun.
 */

export const THEMES = ['light', 'dark', 'system'] as const;

export type Theme = (typeof THEMES)[number];

const KEY = 'theme';

function isTheme(value: unknown): value is Theme {
	return typeof value === 'string' && (THEMES as readonly string[]).includes(value);
}

/** Storage can be blocked outright (private windows, strict settings). */
export function readTheme(): Theme {
	try {
		const stored = localStorage.getItem(KEY);
		return isTheme(stored) ? stored : 'system';
	} catch {
		return 'system';
	}
}

export function applyTheme(theme: Theme): void {
	try {
		localStorage.setItem(KEY, theme);
	} catch {
		// Applied for this page even when it cannot be remembered.
	}

	const dark =
		theme === 'dark' || (theme === 'system' && matchMedia('(prefers-color-scheme: dark)').matches);

	document.documentElement.classList.toggle('dark', dark);
	document.documentElement.style.colorScheme = dark ? 'dark' : 'light';
}
