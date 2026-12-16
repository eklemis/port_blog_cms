import { afterEach, expect, test } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { expectNoA11yViolations } from '$lib/shared/test/a11y';
import ThemeChoice from './theme-choice.svelte';

/**
 * Theme — Screen / Account 68:146, Preferences. "Three states, not two":
 * Light, Dark, and System, which follows the OS and is the default.
 *
 * It writes the same `localStorage.theme` that app.html reads before first
 * paint, so a choice made here is the one the next page load starts in.
 */

const root = document.documentElement;

afterEach(() => {
	localStorage.removeItem('theme');
	root.classList.remove('dark');
});

test('nobody has chosen, so System is chosen', async () => {
	const screen = render(ThemeChoice);

	await expect.element(screen.getByRole('radio', { name: 'System' })).toBeChecked();
	await expect
		.element(screen.getByRole('radiogroup', { name: 'Theme' }))
		.toHaveAccessibleDescription(
			'Three states, not two — System follows your OS and is the default.'
		);
});

test('shows the choice already stored', async () => {
	localStorage.setItem('theme', 'dark');

	const screen = render(ThemeChoice);

	await expect.element(screen.getByRole('radio', { name: 'Dark' })).toBeChecked();
});

test('Dark applies at once and is remembered for the next load', async () => {
	const screen = render(ThemeChoice);

	await screen.getByRole('radio', { name: 'Dark' }).click();

	expect(root.classList.contains('dark')).toBe(true);
	expect(localStorage.getItem('theme')).toBe('dark');
});

test('Light takes dark away again', async () => {
	localStorage.setItem('theme', 'dark');
	root.classList.add('dark');
	const screen = render(ThemeChoice);

	await screen.getByRole('radio', { name: 'Light' }).click();

	expect(root.classList.contains('dark')).toBe(false);
	expect(localStorage.getItem('theme')).toBe('light');
});

test('System follows what the OS says', async () => {
	localStorage.setItem('theme', 'dark');
	const screen = render(ThemeChoice);

	await screen.getByRole('radio', { name: 'System' }).click();

	const osDark = matchMedia('(prefers-color-scheme: dark)').matches;
	expect(root.classList.contains('dark')).toBe(osDark);
	expect(localStorage.getItem('theme')).toBe('system');
});

test('has no WCAG 2.2 AA violations', async () => {
	const screen = render(ThemeChoice);

	await expectNoA11yViolations(screen.container);
});
