import { expect, test } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { expectNoA11yViolations } from '$lib/shared/test/a11y';
import LanguageChoice from './language-choice.svelte';

/**
 * Interface language — Screen / Account 68:146, Preferences. The account
 * screen's form of the "EN ▾" pill: the same choice, drawn as a segmented
 * control because Settings has the room to show both options at once.
 *
 * It follows the pill's rule: while the product speaks one language there is
 * nothing to choose between, so it does not render.
 */

test('does not render while the product speaks one language', async () => {
	const screen = render(LanguageChoice, { locale: 'en', offered: ['en'], onchoose: () => {} });

	expect(screen.container.querySelector('[role="radiogroup"]')).toBeNull();
});

test('offers each language in its own name, the current one chosen', async () => {
	const screen = render(LanguageChoice, {
		locale: 'en',
		offered: ['en', 'id'],
		onchoose: () => {}
	});

	await expect.element(screen.getByRole('radio', { name: 'English' })).toBeChecked();
	await expect.element(screen.getByRole('radio', { name: 'Bahasa Indonesia' })).not.toBeChecked();
	await expect
		.element(screen.getByRole('radiogroup', { name: 'Interface language' }))
		.toHaveAccessibleDescription(
			'Separate from the language a CV or cover letter is written in — that is set per document.'
		);
});

test('choosing another language hands it on', async () => {
	const chosen: string[] = [];
	const screen = render(LanguageChoice, {
		locale: 'en',
		offered: ['en', 'id'],
		onchoose: (locale: string) => chosen.push(locale)
	});

	await screen.getByRole('radio', { name: 'Bahasa Indonesia' }).click();

	expect(chosen).toEqual(['id']);
});

test('has no WCAG 2.2 AA violations', async () => {
	const screen = render(LanguageChoice, {
		locale: 'en',
		offered: ['en', 'id'],
		onchoose: () => {}
	});

	await expectNoA11yViolations(screen.container);
});
