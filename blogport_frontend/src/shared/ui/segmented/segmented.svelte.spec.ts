import { expect, test } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { userEvent } from '@vitest/browser/context';
import { expectNoA11yViolations } from '$lib/shared/test/a11y';
import Segmented from './segmented.svelte';

/**
 * Segmented — one choice out of a few, all visible at once. Screen / Account
 * 68:146 draws it twice: Theme (Light · Dark · System) and Interface language.
 *
 * It is a radio group, because that is what it is: arrow keys move between
 * the options and the choice follows focus, which a row of toggle buttons
 * would have to reimplement and would get subtly wrong.
 */

const THEMES = [
	{ value: 'light', label: 'Light' },
	{ value: 'dark', label: 'Dark' },
	{ value: 'system', label: 'System' }
];

test('names the group and says which option is chosen', async () => {
	const screen = render(Segmented, {
		legend: 'Theme',
		options: THEMES,
		value: 'system',
		onchange: () => {}
	});

	await expect.element(screen.getByRole('radiogroup', { name: 'Theme' })).toBeInTheDocument();
	await expect.element(screen.getByRole('radio', { name: 'System' })).toBeChecked();
	await expect.element(screen.getByRole('radio', { name: 'Light' })).not.toBeChecked();
});

test('choosing an option reports it', async () => {
	const chosen: string[] = [];
	const screen = render(Segmented, {
		legend: 'Theme',
		options: THEMES,
		value: 'system',
		onchange: (value: string) => chosen.push(value)
	});

	await screen.getByRole('radio', { name: 'Dark' }).click();

	expect(chosen).toEqual(['dark']);
	await expect.element(screen.getByRole('radio', { name: 'Dark' })).toBeChecked();
});

test('arrow keys move the choice, as a radio group’s do', async () => {
	const chosen: string[] = [];
	const screen = render(Segmented, {
		legend: 'Theme',
		options: THEMES,
		value: 'light',
		onchange: (value: string) => chosen.push(value)
	});

	await screen.getByRole('radio', { name: 'Light' }).click();
	await userEvent.keyboard('{ArrowRight}');

	expect(chosen.at(-1)).toBe('dark');
});

test('the help reaches a screen reader as the group’s description', async () => {
	const screen = render(Segmented, {
		legend: 'Theme',
		options: THEMES,
		value: 'system',
		help: 'System follows your OS.',
		onchange: () => {}
	});

	await expect
		.element(screen.getByRole('radiogroup', { name: 'Theme' }))
		.toHaveAccessibleDescription('System follows your OS.');
});

test('has no WCAG 2.2 AA violations', async () => {
	const screen = render(Segmented, {
		legend: 'Theme',
		options: THEMES,
		value: 'system',
		help: 'System follows your OS.',
		onchange: () => {}
	});

	await expectNoA11yViolations(screen.container);
});
