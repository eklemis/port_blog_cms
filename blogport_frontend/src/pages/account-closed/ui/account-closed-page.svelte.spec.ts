import { expect, test } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { expectNoA11yViolations } from '$lib/shared/test/a11y';
import AccountClosedPage from './account-closed-page.svelte';

/**
 * `/account/closed` — where J10 ends and where J2 sends `USER_DELETED`.
 * "Land on a plain confirmation page." No frame draws it; the words are §07's,
 * split at the sentence into a heading and what to do about it.
 */

test('says the account is closed, in §07’s words', async () => {
	const screen = render(AccountClosedPage);

	await expect
		.element(screen.getByRole('heading', { level: 1, name: 'That account has been closed.' }))
		.toBeInTheDocument();
	await expect
		.element(screen.getByText('If this is a mistake, contact support.'))
		.toBeInTheDocument();
});

test('offers no way back into the console', async () => {
	// There is no undelete endpoint, and every call with the old tokens is
	// 403 USER_DELETED. A "Sign in" link would be a loop.
	const screen = render(AccountClosedPage);

	const links = screen
		.getByRole('link')
		.elements()
		.map((link) => link.getAttribute('href'));
	expect(links.some((href) => href?.startsWith('/studio') || href?.startsWith('/auth'))).toBe(
		false
	);
});

test('has no WCAG 2.2 AA violations', async () => {
	const screen = render(AccountClosedPage);

	await expectNoA11yViolations(screen.container);
});
