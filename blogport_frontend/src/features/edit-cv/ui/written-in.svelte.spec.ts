import { expect, test } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { expectNoA11yViolations } from '$lib/shared/test/a11y';
import WrittenIn from './written-in.svelte';

/**
 * "Written in English" — Screen / CV builder 69:2, Career Studio §02. The
 * document's language, which is not the interface's: both languages are offered
 * even while the product itself speaks only one.
 */

/** These specs render without the stylesheet, so hit areas are not real. */
const UNSTYLED_GEOMETRY = { rules: { 'target-size': { enabled: false } } };

test('says what the document is written in', async () => {
	const screen = render(WrittenIn, { language: 'id', onchoose: () => {} });

	await expect
		.element(screen.getByRole('button', { name: 'Written in Bahasa Indonesia' }))
		.toBeInTheDocument();
});

test('offers the other language and hands the choice on', async () => {
	const chosen: string[] = [];
	const screen = render(WrittenIn, {
		language: 'en',
		onchoose: (next: string) => chosen.push(next)
	});

	await screen.getByRole('button', { name: 'Written in English' }).click();
	await screen.getByRole('menuitem', { name: 'Bahasa Indonesia' }).click();

	expect(chosen).toEqual(['id']);
});

test('a language this build has no name for is shown, not relabelled', async () => {
	// The API takes any short code. Calling a French résumé English would be a
	// claim about somebody's document that they never made.
	const screen = render(WrittenIn, { language: 'fr', onchoose: () => {} });

	await expect.element(screen.getByRole('button', { name: 'Written in FR' })).toBeInTheDocument();
});

test('has no WCAG 2.2 AA violations', async () => {
	const screen = render(WrittenIn, { language: 'en', onchoose: () => {} });
	await screen.getByRole('button', { name: 'Written in English' }).click();

	await expectNoA11yViolations(screen.container, UNSTYLED_GEOMETRY);
});
